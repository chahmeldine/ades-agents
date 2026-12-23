"""Tartaros (prototype) : exécuter une commande sur une copie d'un Space, dans une sandbox OpenSandbox jetable.

La sandbox n'a aucune variable du serveur, aucun réseau sauf les domaines cités, un CPU et une mémoire bornés.
`run` n'écrit rien dans le Space : il rend les changements, et `apply` les reporte.

Réglages : ADES_SANDBOX_KEY (obligatoire, et c'est elle qui active la sandbox dans le terminal), ADES_SANDBOX_URL
(défaut 127.0.0.1:8080), ADES_SANDBOX_IMAGE, ADES_SANDBOX_ALLOW (domaines, par des virgules), ADES_SANDBOX_TIMEOUT.
Dépendance facultative : pip install opensandbox==1.3.1
"""

from __future__ import annotations

import io
import os
import shlex
import tarfile
import threading
from collections.abc import Callable
from dataclasses import dataclass, field
from datetime import timedelta
from pathlib import Path, PurePosixPath

_SKIP_DIRS = {".git", "node_modules", ".venv", "__pycache__"}
_MAX_BYTES = 50 * 1024 * 1024
_MAX_OUTPUT = 100_000
_UID = 1000


@dataclass
class Result:
    code: int | None
    stdout: str
    stderr: str
    changed: dict[str, bytes] = field(default_factory=dict)
    deleted: list[str] = field(default_factory=list)
    folders: list[str] = field(default_factory=list)
    before: dict[str, bytes] = field(default_factory=dict)


class Stopped(Exception):
    """La personne a arrêté la commande : la sandbox est détruite et rien n'est reporté."""


def enabled() -> bool:
    return bool(os.environ.get("ADES_SANDBOX_KEY"))


def _secret(name: str) -> bool:
    return name == ".env" or name.startswith(".env.") or name.endswith((".pem", ".key"))


def snapshot(root: Path) -> dict[str, bytes]:
    """Les fichiers du Space envoyés à la sandbox. Liens symboliques et fichiers de secrets restent dehors."""
    files: dict[str, bytes] = {}
    total = 0
    for folder, dirs, names in os.walk(root):
        dirs[:] = [d for d in dirs if d not in _SKIP_DIRS]
        for name in names:
            path = Path(folder) / name
            if _secret(name) or path.is_symlink() or not path.is_file():
                continue
            total += path.stat().st_size
            if total > _MAX_BYTES:
                raise ValueError("Space trop gros pour la sandbox (50 Mo maximum)")
            files[path.relative_to(root).as_posix()] = path.read_bytes()
    return files


def folders(root: Path) -> set[str]:
    found: set[str] = set()
    for folder, dirs, _ in os.walk(root):
        dirs[:] = [d for d in dirs if d not in _SKIP_DIRS and not (Path(folder) / d).is_symlink()]
        found.update((Path(folder) / d).relative_to(root).as_posix() for d in dirs)
    return found


def pack(files: dict[str, bytes], dirs: set[str] = frozenset(), executables: set[str] = frozenset()) -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name in sorted(dirs):
            folder = tarfile.TarInfo(name)
            folder.type, folder.mode = tarfile.DIRTYPE, 0o755
            tar.addfile(folder)
        for name, data in files.items():
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(data), 0o755 if name in executables else 0o644
            tar.addfile(info, io.BytesIO(data))
    return out.getvalue()


def unpack(blob: bytes) -> dict[str, bytes]:
    """Lit en mémoire une archive venue de la sandbox, donc non fiable : fichiers ordinaires, chemins relatifs."""
    files: dict[str, bytes] = {}
    total = 0
    with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as tar:
        for member in tar:
            path = PurePosixPath(member.name)
            if not member.isfile() or path.is_absolute() or ".." in path.parts or _secret(path.name):
                continue
            if _SKIP_DIRS.intersection(path.parts):
                continue
            total += member.size
            if total > _MAX_BYTES:
                raise ValueError("Résultat trop gros (50 Mo maximum)")
            files[path.as_posix()] = tar.extractfile(member).read()  # type: ignore[union-attr]
    return files


def run(
    root: Path,
    command: str,
    *,
    allow: tuple[str, ...] = (),
    timeout: int = 300,
    cpu: str = "1",
    memory: str = "1Gi",
    cwd: str = "",
    cancel: threading.Event | None = None,
    on_output: Callable[[str], None] | None = None,
) -> Result:
    from opensandbox import SandboxSync
    from opensandbox.config import ConnectionConfigSync
    from opensandbox.models.execd import RunCommandOpts
    from opensandbox.models.execd_sync import ExecutionHandlersSync
    from opensandbox.models.sandboxes import NetworkPolicy, NetworkRule

    key = os.environ.get("ADES_SANDBOX_KEY")
    if not key:
        raise RuntimeError("ADES_SANDBOX_KEY manque : le serveur de sandbox doit être protégé par une clé")
    cancel = cancel or threading.Event()
    before, known = snapshot(root), folders(root)
    executables = {n for n in before if (root / n).stat().st_mode & 0o111}
    if cancel.is_set():
        raise Stopped
    sandbox = SandboxSync.create(
        os.environ.get("ADES_SANDBOX_IMAGE", "python:3.12-slim-bookworm"),
        connection_config=ConnectionConfigSync(domain=os.environ.get("ADES_SANDBOX_URL", "127.0.0.1:8080"), api_key=key),
        # Durée de vie bornée côté serveur : la sandbox disparaît même si ADÈS s'arrête en route.
        timeout=timedelta(seconds=timeout + 120),
        ready_timeout=timedelta(seconds=90),
        resource={"cpu": cpu, "memory": memory},
        network_policy=NetworkPolicy(default_action="deny", egress=[NetworkRule(action="allow", target=d) for d in allow]),
    )
    finished = threading.Event()

    def watch() -> None:
        while not finished.wait(0.2):
            if cancel.is_set():
                sandbox.kill()
                return

    watcher = threading.Thread(target=watch, daemon=True)
    try:
        watcher.start()

        def sh(cmd: str, seconds: int, where: str = "/tmp", handlers=None):
            if cancel.is_set():
                raise Stopped
            opts = RunCommandOpts(working_directory=where, timeout=timedelta(seconds=seconds), uid=_UID, gid=_UID)
            return sandbox.commands.run(cmd, opts=opts, handlers=handlers)

        def must(cmd: str) -> None:
            done = sh(cmd, 60)
            if done.exit_code != 0:
                raise RuntimeError("Échange avec la sandbox impossible : " + _text(done.logs.stderr))

        sandbox.files.write_file("/tmp/in.tgz", pack(before, known, executables), mode=644)
        where = "/tmp/space" + (f"/{cwd}" if cwd else "")
        must(f"mkdir /tmp/space && tar -xzf /tmp/in.tgz -C /tmp/space && mkdir -p {shlex.quote(where)}")
        forward = (lambda m: on_output(m.text)) if on_output else None
        done = sh(command, timeout, where, ExecutionHandlersSync(on_stdout=forward, on_stderr=forward))
        must(f"tar -czf /tmp/out.tgz -C /tmp/space . && test $(stat -c %s /tmp/out.tgz) -le {_MAX_BYTES}")
        blob = sandbox.files.read_bytes("/tmp/out.tgz")
        after = unpack(blob)
        if cancel.is_set():
            raise Stopped
        return Result(
            code=done.exit_code,
            stdout=_text(done.logs.stdout),
            stderr=_text(done.logs.stderr),
            changed={n: d for n, d in after.items() if before.get(n) != d},
            deleted=sorted(n for n in before if n not in after),
            folders=sorted(unpack_folders(blob) - known),
            before=before,
        )
    except Exception as error:
        if cancel.is_set():
            raise Stopped from error
        raise
    finally:
        finished.set()
        watcher.join(timeout=10)
        try:
            # Toujours détruire : « Arrêter » a pu être cliqué avant que le veilleur ne le voie.
            sandbox.kill()
        except Exception:
            if not cancel.is_set():
                raise
        finally:
            sandbox.close()


def unpack_folders(blob: bytes) -> set[str]:
    with tarfile.open(fileobj=io.BytesIO(blob), mode="r:gz") as tar:
        paths = [PurePosixPath(m.name) for m in tar if m.isdir()]
    return {p.as_posix() for p in paths if p.parts and not p.is_absolute() and ".." not in p.parts and not _SKIP_DIRS.intersection(p.parts)}


def apply(root: Path, result: Result) -> list[str]:
    """Reporte les changements dans le Space. Rend les chemins refusés : lien symbolique, ou fichier changé entre-temps."""
    root = root.resolve()
    refused: list[str] = []

    def inside(name: str) -> Path | None:
        target = root / name
        return target if target.resolve() == target else None

    for name in result.folders:
        target = inside(name)
        try:
            if target is None:
                raise OSError
            target.mkdir(parents=True, exist_ok=True)
        except OSError:
            refused.append(name)
    for name in [*result.deleted, *result.changed]:
        target = inside(name)
        try:
            if target is None or (target.read_bytes() if target.exists() else None) != result.before.get(name):
                raise OSError
            if name in result.changed:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(result.changed[name])
            else:
                target.unlink()
        except OSError:
            refused.append(name)
    return refused


def _text(messages) -> str:
    return "".join(m.text for m in messages)[-_MAX_OUTPUT:]
