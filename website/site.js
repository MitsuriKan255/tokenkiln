// Tokenkiln website: small progressive touches. The page works the same without this file.
'use strict';

// Put the visitor's own platform first in the download row.
(function () {
  var p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
  if (/win/i.test(p)) document.documentElement.classList.add('os-win');
  else if (/linux/i.test(p) && !/android/i.test(navigator.userAgent)) document.documentElement.classList.add('os-linux');
})();

document.addEventListener('DOMContentLoaded', function () {
  // The demo total runs up once, like a meter. The real figure is already in the HTML.
  var el = document.getElementById('total');
  var still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (el && !still) {
    var to = parseFloat(el.getAttribute('data-to'));
    var fmt = new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' });
    var t0 = null, dur = 1100;
    var step = function (t) {
      if (t0 === null) t0 = t;
      var k = Math.min(1, (t - t0) / dur);
      var e = 1 - Math.pow(2, -10 * k); // exponential ease-out
      el.textContent = fmt.format(k < 1 ? to * e : to);
      if (k < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }

  // Copy buttons for the checksums, shown only when the clipboard is available.
  if (navigator.clipboard && window.isSecureContext) {
    document.querySelectorAll('[data-copy]').forEach(function (btn) {
      var code = document.querySelector('[data-sha="' + btn.getAttribute('data-copy') + '"]');
      if (!code) return;
      btn.hidden = false;
      btn.setAttribute('aria-label', 'Copy SHA-256 checksum');
      btn.addEventListener('click', function () {
        navigator.clipboard.writeText(code.textContent.trim()).then(function () {
          btn.textContent = 'Copied';
          setTimeout(function () { btn.textContent = 'Copy'; }, 1600);
        });
      });
    });
  }
});
