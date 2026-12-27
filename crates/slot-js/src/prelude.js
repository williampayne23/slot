// What a game written for a browser expects to find, and slot can give it without one.
globalThis.window = globalThis;
globalThis.self = globalThis;
(function () {
  let data = {};
  try { data = JSON.parse(slot.load() || '{}') || {}; } catch (e) { data = {}; }
  let dirty = false;
  globalThis.localStorage = {
    getItem: k => (Object.prototype.hasOwnProperty.call(data, k) ? data[k] : null),
    setItem: (k, v) => { data[k] = String(v); dirty = true; },
    removeItem: k => { delete data[k]; dirty = true; },
  };
  const say = (...a) => slot.log(a.map(x => (typeof x === 'string' ? x : JSON.stringify(x))).join(' '));
  globalThis.console = { log: say, info: say, warn: say, error: say, debug: say };
  let timers = [], next = 1;
  globalThis.setTimeout = (f, ms) => { timers.push({ id: next, at: Date.now() + (ms || 0), f }); return next++; };
  globalThis.clearTimeout = id => { timers = timers.filter(t => t.id !== id); };
  globalThis.__tick = (held, pressed) => {
    const now = Date.now(), due = timers.filter(t => t.at <= now);
    timers = timers.filter(t => t.at > now);
    for (const t of due) t.f();
    if (typeof globalThis.frame === 'function') globalThis.frame(held, pressed);
    if (dirty) { dirty = false; slot.save(JSON.stringify(data)); }
  };
})();
