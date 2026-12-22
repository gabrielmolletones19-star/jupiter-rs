(function () {
  "use strict";
  var list = document.getElementById("list");
  var html = [];
  for (var i = 0; i < 1200; i++) {
    html.push('<div data-i="' + i + '">Elemento ' + i + ' · carga local de prueba S3 · texto repetido para medir DOM</div>');
  }
  list.innerHTML = html.join("");

  var ticks = 0;
  setInterval(function () {
    ticks += 1;
    var clock = document.getElementById("clock");
    if (clock) clock.textContent = "reloj: " + ticks + " ticks";
  }, 250);

  var fetchStatus = document.getElementById("fetch-status");
  if (window.fetch) {
    fetch("/api/data")
      .then(function (r) { return r.json(); })
      .then(function (data) {
        if (fetchStatus) fetchStatus.textContent = "fetch: ok=" + data.ok + " items=" + data.items.length;
      })
      .catch(function (err) {
        if (fetchStatus) fetchStatus.textContent = "fetch: error " + String(err);
      });
  } else if (fetchStatus) {
    fetchStatus.textContent = "fetch: no disponible";
  }

  try {
    var canvas = document.getElementById("canvas");
    var ctx = canvas.getContext("2d");
    var x = 0;
    function draw() {
      if (!ctx) return;
      ctx.fillStyle = "#eef4ff";
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.fillStyle = "#2a9d8f";
      ctx.fillRect(x, 40, 48, 48);
      ctx.fillStyle = "#172033";
      ctx.fillRect(12, 104, 3, 20);
      x = (x + 3) % (canvas.width - 48);
      if (ticks < 40) window.requestAnimationFrame(draw);
    }
    draw();
  } catch (err) {
    if (fetchStatus) fetchStatus.textContent = "canvas: error " + String(err);
  }

  console.log("S3_HEAVY_READY items=" + list.children.length + " scripts=" + document.scripts.length);
})();
