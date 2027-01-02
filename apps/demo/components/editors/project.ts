// L'état d'un montage à l'écran : on change librement « spec », puis « commit » range une étape d'annulation et enregistre.
import { computed, ref } from "vue";
import { close, type Spec } from "./timeline";
export function useProject(change: (text: string) => void) {
  const spec = ref<Spec>({ clips: [], tracks: [], layers: [] });
  const past = ref<string[]>([]), future = ref<string[]>([]);
  let now = "";
  const set = (s: Spec) => { spec.value = s; now = JSON.stringify(s); past.value = []; future.value = []; };
  function commit() {
    const next = JSON.stringify(spec.value);
    if (next === now) return false;
    past.value = [...past.value, now].slice(-100);
    future.value = [];
    now = next;
    change(close(spec.value));
    return true;
  }
  function move(a: typeof past, b: typeof past) {
    const last = a.value.at(-1);
    if (last === undefined) return;
    a.value = a.value.slice(0, -1);
    b.value = [...b.value, now];
    now = last;
    spec.value = JSON.parse(last);
    change(close(spec.value));
  }
  return { spec, set, commit, undo: () => move(past, future), redo: () => move(future, past), canUndo: computed(() => past.value.length > 0), canRedo: computed(() => future.value.length > 0) };
}
/** Suit un glissé de la souris ou du doigt jusqu'au relâchement. */
export function drag(e: PointerEvent, move: (dx: number, dy: number, e: PointerEvent) => void, done?: (moved: boolean) => void) {
  const x = e.clientX, y = e.clientY;
  let moved = false;
  const on = (m: PointerEvent) => { if (Math.abs(m.clientX - x) + Math.abs(m.clientY - y) > 2) moved = true; if (moved) move(m.clientX - x, m.clientY - y, m); };
  const off = () => { removeEventListener("pointermove", on); removeEventListener("pointerup", off); removeEventListener("pointercancel", off); done?.(moved); };
  addEventListener("pointermove", on);
  addEventListener("pointerup", off);
  addEventListener("pointercancel", off);
}
