"""Tartaros (prototype) : exécuter une commande sur une copie d'un Space, dans une sandbox OpenSandbox jetable.

La sandbox n'a aucune variable du serveur, aucun réseau sauf les domaines cités, un CPU et une mémoire bornés.
Rien n'est écrit dans le Space : les fichiers modifiés sont rendus à l'appelant, qui décide de les appliquer.

Réglages : ADES_SANDBOX_URL (défaut 127.0.0.1:8080), ADES_SANDBOX_KEY (obligatoire), ADES_SANDBOX_IMAGE.
Dépendance facultative : pip install opensandbox==1.3.1
"""

from __future__ import annotations

import io
import os
import tarfile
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


def pack(files: dict[str, bytes]) -> bytes:
    out = io.BytesIO()
    with tarfile.open(fileobj=out, mode="w:gz") as tar:
        for name, data in files.items():
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(data), 0o644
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


def run(root: Path, command: str, *, allow: tuple[str, ...] = (), timeout: int = 300, cpu: str = "1", memory: str = "1Gi") -> Result:
    from opensandbox import SandboxSync
    from opensandbox.config import ConnectionConfigSync
    from opensandbox.models.execd import RunCommandOpts
    from opensandbox.models.sandboxes import NetworkPolicy, NetworkRule

    key = os.environ.get("ADES_SANDBOX_KEY")
    if not key:
        raise RuntimeError("ADES_SANDBOX_KEY manque : le serveur de sandbox doit être protégé par une clé")
    before = snapshot(root)
    sandbox = SandboxSync.create(
        os.environ.get("ADES_SANDBOX_IMAGE", "python:3.12-slim-bookworm"),
        connection_config=ConnectionConfigSync(domain=os.environ.get("ADES_SANDBOX_URL", "127.0.0.1:8080"), api_key=key),
        # Durée de vie bornée côté serveur : la sandbox disparaît même si ADÈS s'arrête en route.
        timeout=timedelta(seconds=timeout + 120),
        ready_timeout=timedelta(seconds=90),
        resource={"cpu": cpu, "memory": memory},
        network_policy=NetworkPolicy(default_action="deny", egress=[NetworkRule(action="allow", target=d) for d in allow]),
    )
    try:

        def sh(cmd: str, seconds: int, cwd: str = "/tmp"):
            opts = RunCommandOpts(working_directory=cwd, timeout=timedelta(seconds=seconds), uid=_UID, gid=_UID)
            return sandbox.commands.run(cmd, opts=opts)

        def must(cmd: str) -> None:
            done = sh(cmd, 60)
            if done.exit_code != 0:
                raise RuntimeError("Préparation de la sandbox impossible : " + _text(done.logs.stderr))

        sandbox.files.write_file("/tmp/in.tgz", pack(before), mode=644)
        must("mkdir /tmp/space && tar -xzf /tmp/in.tgz -C /tmp/space")
        done = sh(command, timeout, "/tmp/space")
        must(f"tar -czf /tmp/out.tgz -C /tmp/space . && test $(stat -c %s /tmp/out.tgz) -le {_MAX_BYTES}")
        after = unpack(sandbox.files.read_bytes("/tmp/out.tgz"))
        return Result(
            code=done.exit_code,
            stdout=_text(done.logs.stdout),
            stderr=_text(done.logs.stderr),
            changed={n: d for n, d in after.items() if before.get(n) != d},
            deleted=sorted(n for n in before if n not in after),
        )
    finally:
        try:
            sandbox.kill()
        finally:
            sandbox.close()


def _text(messages) -> str:
    return "".join(m.text for m in messages)[-_MAX_OUTPUT:]
