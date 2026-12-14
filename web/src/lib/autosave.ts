/**
 * Saving a moment after the last change. `soon` is called on every change; `now` saves at once
 * if a save is waiting, for when the thing being edited is about to be left.
 */
export function autosave(save: () => void, wait = 700) {
  let timer: ReturnType<typeof setTimeout> | undefined

  function soon() {
    clearTimeout(timer)
    timer = setTimeout(() => {
      timer = undefined
      save()
    }, wait)
  }

  function now() {
    if (timer === undefined) return
    clearTimeout(timer)
    timer = undefined
    save()
  }

  return { soon, now }
}
