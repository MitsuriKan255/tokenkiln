// Stops the clock at the moment the demo screenshots show (11 Dec 2026, 08:40 local time),
// so the app draws the same month on every run. Used in the browser and by figures.js.
(function (g) {
  var FIXED = new g.Date(2026, 11, 11, 8, 40).getTime();
  var Real = g.Date;
  function Fixed() {
    if (!new.target) return new Real(FIXED).toString();
    return arguments.length ? new (Function.prototype.bind.apply(Real, [null].concat([].slice.call(arguments))))() : new Real(FIXED);
  }
  Fixed.prototype = Real.prototype;
  Fixed.now = function () { return FIXED; };
  Fixed.parse = Real.parse;
  Fixed.UTC = Real.UTC;
  g.Date = Fixed;
})(globalThis);
