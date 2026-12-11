// Tokenkiln website: light or dark. It follows the system until the visitor picks one;
// that choice stays in this browser's local storage and is never sent anywhere.
'use strict';
(function () {
  var KEY = 'tk-theme';
  var root = document.documentElement;
  var sys = window.matchMedia('(prefers-color-scheme: dark)');
  var saved = null;
  try { saved = localStorage.getItem(KEY); } catch (e) {}
  if (saved === 'light' || saved === 'dark') root.setAttribute('data-theme', saved);

  function isDark() {
    var t = root.getAttribute('data-theme');
    return t ? t === 'dark' : sys.matches;
  }

  document.addEventListener('DOMContentLoaded', function () {
    var b = document.querySelector('.theme');
    if (!b) return;
    var sync = function () { b.setAttribute('aria-pressed', String(isDark())); };
    b.hidden = false;
    sync();
    b.addEventListener('click', function () {
      var next = isDark() ? 'light' : 'dark';
      // Back to the system setting when the pick matches it, so nothing is stored without need.
      if ((next === 'dark') === sys.matches) {
        root.removeAttribute('data-theme');
        try { localStorage.removeItem(KEY); } catch (e) {}
      } else {
        root.setAttribute('data-theme', next);
        try { localStorage.setItem(KEY, next); } catch (e) {}
      }
      sync();
    });
    sys.addEventListener('change', sync);
  });
})();
