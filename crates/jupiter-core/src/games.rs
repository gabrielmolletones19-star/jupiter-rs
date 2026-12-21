//! Página interna de juegos offline (`Juegos`): 2048 y Serpiente.
//!
//! HTML/CSS/JS autocontenido (sin red, sin recursos externos ni servidor). Se abre bajo
//! demanda en una pestaña desde la paleta (`Ctrl+K` → Juegos) y solo consume CPU mientras
//! se juega: 2048 es dirigido por eventos y Serpiente detiene su temporizador al pausar,
//! terminar o cambiar de juego/pestaña.

use crate::config::Config;

/// Título de la página (también lo usa la pestaña).
pub const TITLE: &str = "Juegos";

const PAGE_CSS: &str = r#"
.shell{max-width:980px}
.games-head{display:flex;align-items:flex-end;justify-content:space-between;gap:18px;flex-wrap:wrap;margin-bottom:18px}
.tabs{display:flex;gap:8px;margin-bottom:14px;flex-wrap:wrap}
.tab{appearance:none;cursor:pointer;font:inherit;font-size:13px;font-weight:700;padding:9px 16px;border-radius:11px;color:var(--muted);background:rgba(255,255,255,.04);border:1px solid var(--border);transition:color .15s,border-color .15s,background .15s}
.tab:hover{color:#fff;border-color:rgba(124,108,255,.55);background:rgba(124,108,255,.09)}
.tab.on{color:#141824;background:linear-gradient(135deg,#d6d0ff,#9fb8ff);border-color:transparent;box-shadow:0 5px 16px rgba(124,108,255,.22)}
.tab:focus-visible,.btn:focus-visible{outline:2px solid var(--accent-2);outline-offset:2px}
.panel{display:none}
.panel.on{display:flex;flex-direction:column}
.play-card{padding:20px 22px;gap:16px}
.game-top{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap}
.scores{display:flex;gap:8px;flex-wrap:wrap}
.score{display:flex;flex-direction:column;gap:1px;min-width:84px;padding:8px 12px;border-radius:12px;background:rgba(255,255,255,.045);border:1px solid var(--border)}
.score span{font-size:10px;font-weight:700;letter-spacing:.10em;text-transform:uppercase;color:var(--muted)}
.score strong{font-size:19px;line-height:1.1;color:var(--text-strong);font-variant-numeric:tabular-nums}
.actions{display:flex;gap:8px;flex-wrap:wrap}
.btn{appearance:none;cursor:pointer;font:inherit;font-size:12.5px;font-weight:700;padding:9px 14px;border-radius:11px;color:var(--text);background:rgba(255,255,255,.05);border:1px solid var(--border);transition:filter .15s,border-color .15s,background .15s,color .15s}
.btn:hover{color:#fff;border-color:rgba(124,108,255,.55);background:rgba(124,108,255,.10)}
.btn.primary{color:#141824;background:linear-gradient(135deg,#d6d0ff,#9fb8ff);border-color:transparent;box-shadow:0 5px 16px rgba(124,108,255,.22)}
.btn.primary:hover{filter:brightness(1.06);border-color:transparent;background:linear-gradient(135deg,#d6d0ff,#9fb8ff)}
.game-area{display:flex;align-items:flex-start;justify-content:center;gap:22px;flex-wrap:wrap}
.board2048{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px;width:min(380px,84vw);aspect-ratio:1;padding:10px;border-radius:18px;background:rgba(255,255,255,.035);border:1px solid var(--border);box-shadow:var(--shadow);user-select:none}
.cell{display:grid;place-items:center;min-width:0;min-height:0;border-radius:12px;background:rgba(255,255,255,.045);font-weight:800;font-size:clamp(20px,4.6vw,32px);line-height:1;color:var(--text-strong);font-variant-numeric:tabular-nums;transition:background .08s,color .08s}
.cell.t2{background:rgba(255,255,255,.065)}
.cell.t4{background:rgba(255,255,255,.10)}
.cell.t8{background:rgba(159,184,255,.16);color:#dfe7ff}
.cell.t16{background:rgba(159,184,255,.25);color:#eef3ff}
.cell.t32{background:rgba(124,108,255,.34);color:#f2efff}
.cell.t64{background:rgba(124,108,255,.48);color:#fff}
.cell.t128{background:linear-gradient(135deg,#7c6cff,#9fb8ff);color:#10131c}
.cell.t256{background:linear-gradient(135deg,#8f7dff,#bcd0ff);color:#10131c}
.cell.t512{background:linear-gradient(135deg,#ffd28a,#ff9d6c);color:#1c1206}
.cell.t1024{background:linear-gradient(135deg,#ff9d6c,#ff6b6b);color:#210909}
.cell.t2048,.cell.tbig{background:linear-gradient(135deg,#7ee2a8,#63d5a8);color:#072116}
.cell.pop{animation:pop .12s ease}
@keyframes pop{0%{transform:scale(.92)}100%{transform:scale(1)}}
#snake-canvas{display:block;width:min(420px,86vw);aspect-ratio:1;height:auto;border-radius:18px;border:1px solid var(--border);background:#0b0e15;box-shadow:var(--shadow);touch-action:none}
.side{flex:1;min-width:190px;max-width:260px;display:flex;flex-direction:column;gap:10px}
.status{margin:0;padding:10px 12px;border-radius:12px;background:rgba(255,255,255,.04);border:1px solid var(--border);color:var(--text-strong);font-size:13px;font-weight:650;line-height:1.35}
.status.win{color:#b9f5d9;border-color:rgba(126,226,168,.32);background:rgba(126,226,168,.08)}
.status.over{color:#ffd0d0;border-color:rgba(255,139,139,.32);background:rgba(255,139,139,.08)}
.hints-game{margin:0;color:var(--muted);font-size:12px;line-height:1.5}
.hints-game kbd{font:inherit;font-size:10.5px;font-weight:650;color:#cfd5e2;padding:2px 6px;border-radius:6px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.08)}
.offline-note{margin:18px 0 0;color:var(--faint);font-size:11.5px}
@media(max-width:720px){.side{max-width:none;width:min(420px,100%)}}
"#;

const SCRIPT: &str = r#"
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var activeGame = '2048';

  /* ================= 2048 ================= */
  var board = new Array(16).fill(0);
  var score2048 = 0, best2048 = 0, won2048 = false, over2048 = false;
  var boardEl = $('board-2048');
  var cells2048 = [];
  function init2048Dom() {
    if (!boardEl) return;
    var frag = document.createDocumentFragment();
    for (var i = 0; i < 16; i++) {
      var c = document.createElement('div');
      c.className = 'cell';
      c.setAttribute('data-i', String(i));
      frag.appendChild(c);
      cells2048.push(c);
    }
    boardEl.appendChild(frag);
  }
  function render2048() {
    for (var i = 0; i < 16; i++) {
      var v = board[i];
      var c = cells2048[i];
      if (!c) continue;
      c.textContent = v ? String(v) : '';
      var cls = 'cell';
      if (v) cls += v <= 2048 ? (' t' + v) : ' tbig';
      c.className = cls;
    }
    var s = $('score-2048'), b = $('best-2048');
    if (s) s.textContent = String(score2048);
    if (b) b.textContent = String(best2048);
  }
  function setStatus2048(text, kind) {
    var el = $('status-2048');
    if (!el) return;
    el.textContent = text;
    el.className = 'status' + (kind ? ' ' + kind : '');
  }
  function emptyCells() {
    var out = [];
    for (var i = 0; i < 16; i++) if (board[i] === 0) out.push(i);
    return out;
  }
  function addRandomTile() {
    var cells = emptyCells();
    if (!cells.length) return false;
    var idx = cells[Math.floor(Math.random() * cells.length)];
    board[idx] = Math.random() < 0.9 ? 2 : 4;
    return true;
  }
  function new2048() {
    for (var i = 0; i < 16; i++) board[i] = 0;
    score2048 = 0;
    won2048 = false;
    over2048 = false;
    addRandomTile();
    addRandomTile();
    render2048();
    setStatus2048('Desliza con flechas o WASD para unir números iguales.');
  }
  function slideLine(line) {
    var nums = [];
    for (var i = 0; i < 4; i++) if (line[i]) nums.push(line[i]);
    var out = [];
    var gained = 0;
    for (var j = 0; j < nums.length; j++) {
      if (j + 1 < nums.length && nums[j] === nums[j + 1]) {
        var merged = nums[j] * 2;
        out.push(merged);
        gained += merged;
        j++;
      } else {
        out.push(nums[j]);
      }
    }
    while (out.length < 4) out.push(0);
    var moved = false;
    for (var k = 0; k < 4; k++) if (out[k] !== line[k]) moved = true;
    return { vals: out, gained: gained, moved: moved };
  }
  function hasMoves2048() {
    if (board.indexOf(0) !== -1) return true;
    for (var r = 0; r < 4; r++) {
      for (var c = 0; c < 4; c++) {
        var v = board[r * 4 + c];
        if (c < 3 && v === board[r * 4 + c + 1]) return true;
        if (r < 3 && v === board[(r + 1) * 4 + c]) return true;
      }
    }
    return false;
  }
  function move2048(dir) {
    if (over2048) return false;
    var moved = false, gained = 0;
    if (dir === 'left' || dir === 'right') {
      for (var r = 0; r < 4; r++) {
        var line = [];
        for (var c = 0; c < 4; c++) line.push(board[r * 4 + c]);
        if (dir === 'right') line.reverse();
        var res = slideLine(line);
        if (res.moved) moved = true;
        gained += res.gained;
        if (dir === 'right') res.vals.reverse();
        for (var c2 = 0; c2 < 4; c2++) board[r * 4 + c2] = res.vals[c2];
      }
    } else {
      for (var c3 = 0; c3 < 4; c3++) {
        var col = [];
        for (var r2 = 0; r2 < 4; r2++) col.push(board[r2 * 4 + c3]);
        if (dir === 'down') col.reverse();
        var res2 = slideLine(col);
        if (res2.moved) moved = true;
        gained += res2.gained;
        if (dir === 'down') res2.vals.reverse();
        for (var r3 = 0; r3 < 4; r3++) board[r3 * 4 + c3] = res2.vals[r3];
      }
    }
    if (!moved) return false;
    score2048 += gained;
    if (score2048 > best2048) best2048 = score2048;
    if (!won2048 && board.indexOf(2048) !== -1) {
      won2048 = true;
      setStatus2048('¡Llegaste a 2048! Puedes seguir jugando.', 'win');
    }
    addRandomTile();
    over2048 = !hasMoves2048();
    if (over2048) setStatus2048('Sin movimientos posibles. Pulsa «Nuevo juego».', 'over');
    render2048();
    return true;
  }

  /* ================= Serpiente ================= */
  var COLS = 20, ROWS = 20, CELL = 21;
  var canvas = $('snake-canvas');
  var ctx = canvas ? canvas.getContext('2d') : null;
  var snake = {
    body: [],
    dir: { x: 1, y: 0 },
    nextDir: { x: 1, y: 0 },
    food: { x: 15, y: 10 },
    score: 0,
    best: 0,
    running: false,
    paused: false,
    over: false,
    timer: null,
    won: false
  };
  function snakePlaceFood() {
    var free = [];
    for (var y = 0; y < ROWS; y++) {
      for (var x = 0; x < COLS; x++) {
        var taken = false;
        for (var i = 0; i < snake.body.length; i++) {
          if (snake.body[i].x === x && snake.body[i].y === y) { taken = true; break; }
        }
        if (!taken) free.push({ x: x, y: y });
      }
    }
    if (!free.length) return null;
    return free[Math.floor(Math.random() * free.length)];
  }
  function drawSnake() {
    if (!ctx) return;
    var W = COLS * CELL;
    ctx.fillStyle = '#0b0e15';
    ctx.fillRect(0, 0, W, W);
    ctx.strokeStyle = 'rgba(255,255,255,.035)';
    ctx.lineWidth = 1;
    for (var i = 1; i < COLS; i++) {
      ctx.beginPath(); ctx.moveTo(i * CELL, 0); ctx.lineTo(i * CELL, W); ctx.stroke();
      ctx.beginPath(); ctx.moveTo(0, i * CELL); ctx.lineTo(W, i * CELL); ctx.stroke();
    }
    if (snake.food) {
      ctx.fillStyle = '#ff9d6c';
      ctx.beginPath();
      ctx.arc(snake.food.x * CELL + CELL / 2, snake.food.y * CELL + CELL / 2, CELL * 0.34, 0, Math.PI * 2);
      ctx.fill();
    }
    for (var j = 0; j < snake.body.length; j++) {
      var seg = snake.body[j];
      ctx.fillStyle = j === 0 ? '#d6d0ff' : (j % 2 === 0 ? '#8f7fef' : '#7c6cff');
      var x = seg.x * CELL + 2, y = seg.y * CELL + 2, s = CELL - 4;
      ctx.beginPath();
      if (ctx.roundRect) ctx.roundRect(x, y, s, s, 5);
      else ctx.rect(x, y, s, s);
      ctx.fill();
    }
  }
  function snakeUI() {
    var s = $('score-snake'), b = $('best-snake'), btn = $('snake-toggle'), st = $('status-snake');
    if (s) s.textContent = String(snake.score);
    if (b) b.textContent = String(snake.best);
    if (btn) btn.textContent = snake.running ? 'Pausar' : (snake.over ? 'Reiniciar' : (snake.paused ? 'Reanudar' : 'Iniciar'));
    if (st) {
      var text = snake.over ? 'Fin de la partida. Pulsa Reiniciar o Espacio.' : (snake.running ? 'En marcha' : (snake.paused ? 'En pausa' : 'Pulsa Iniciar o Espacio'));
      if (snake.won) text = '¡Serpiente completa! Increíble.';
      st.textContent = text;
      st.className = 'status' + (snake.over ? ' over' : (snake.won ? ' win' : ''));
    }
  }
  function stopSnakeTimer() {
    if (snake.timer) { clearInterval(snake.timer); snake.timer = null; }
  }
  function resetSnake() {
    stopSnakeTimer();
    snake.body = [{ x: 8, y: 10 }, { x: 7, y: 10 }, { x: 6, y: 10 }];
    snake.dir = { x: 1, y: 0 };
    snake.nextDir = { x: 1, y: 0 };
    snake.score = 0;
    snake.running = false;
    snake.paused = false;
    snake.over = false;
    snake.won = false;
    snake.food = snakePlaceFood();
    drawSnake();
    snakeUI();
  }
  function snakeStep() {
    if (!snake.running || snake.over) return;
    snake.dir = snake.nextDir;
    var head = snake.body[0];
    var nx = head.x + snake.dir.x, ny = head.y + snake.dir.y;
    if (nx < 0 || ny < 0 || nx >= COLS || ny >= ROWS) return endSnake();
    for (var i = 0; i < snake.body.length - 1; i++) {
      if (snake.body[i].x === nx && snake.body[i].y === ny) return endSnake();
    }
    snake.body.unshift({ x: nx, y: ny });
    if (snake.food && nx === snake.food.x && ny === snake.food.y) {
      snake.score += 1;
      if (snake.score > snake.best) snake.best = snake.score;
      snake.food = snakePlaceFood();
      if (!snake.food) {
        snake.running = false;
        snake.won = true;
        stopSnakeTimer();
      }
    } else {
      snake.body.pop();
    }
    drawSnake();
    snakeUI();
  }
  function endSnake() {
    snake.over = true;
    snake.running = false;
    snake.paused = false;
    stopSnakeTimer();
    snakeUI();
  }
  function startSnake() {
    if (snake.over) resetSnake();
    snake.running = true;
    snake.paused = false;
    if (!snake.timer) snake.timer = setInterval(snakeStep, 130);
    snakeUI();
  }
  function pauseSnake() {
    if (snake.running) snake.paused = true;
    snake.running = false;
    stopSnakeTimer();
    snakeUI();
  }
  function toggleSnake() {
    if (snake.running) pauseSnake();
    else startSnake();
  }
  function setSnakeDir(x, y) {
    if (snake.over) return;
    if (x === -snake.dir.x && y === -snake.dir.y) return;
    if (x === snake.nextDir.x && y === snake.nextDir.y) return;
    snake.nextDir = { x: x, y: y };
    if (!snake.running) startSnake();
  }

  /* ================= Pestañas y teclado ================= */
  function setActive(name) {
    if (name !== '2048' && name !== 'snake') return;
    activeGame = name;
    document.querySelectorAll('[data-game]').forEach(function (b) {
      var on = b.dataset.game === name;
      b.classList.toggle('on', on);
      b.setAttribute('aria-selected', on ? 'true' : 'false');
    });
    document.querySelectorAll('.panel').forEach(function (p) {
      p.classList.toggle('on', p.id === 'game-' + name);
    });
    if (name !== 'snake' && snake.running) pauseSnake();
    if (name === 'snake') drawSnake();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  }
  document.querySelectorAll('[data-game]').forEach(function (btn) {
    btn.addEventListener('click', function () { setActive(btn.dataset.game); });
  });
  var newBtn = $('new-2048');
  if (newBtn) newBtn.addEventListener('click', function () {
    new2048();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  });
  var snakeBtn = $('snake-toggle');
  if (snakeBtn) snakeBtn.addEventListener('click', function () {
    toggleSnake();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  });
  var snakeReset = $('snake-reset');
  if (snakeReset) snakeReset.addEventListener('click', function () {
    resetSnake();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  });
  document.addEventListener('keydown', function (e) {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    var k = e.key;
    var lk = k.length === 1 ? k.toLowerCase() : k;
    if (activeGame === '2048') {
      var map = {
        ArrowLeft: 'left', ArrowRight: 'right', ArrowUp: 'up', ArrowDown: 'down',
        a: 'left', d: 'right', w: 'up', s: 'down'
      };
      if (map[lk]) {
        e.preventDefault();
        move2048(map[lk]);
      }
      return;
    }
    if (activeGame === 'snake') {
      if (lk === ' ' || k === 'Spacebar') { e.preventDefault(); toggleSnake(); return; }
      var dirs = {
        ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1],
        a: [-1, 0], d: [1, 0], w: [0, -1], s: [0, 1]
      };
      if (dirs[lk]) {
        e.preventDefault();
        setSnakeDir(dirs[lk][0], dirs[lk][1]);
      }
    }
  });
  document.addEventListener('visibilitychange', function () {
    if (document.hidden && snake.running) pauseSnake();
  });

  init2048Dom();
  new2048();
  resetSnake();

  /* Hook de solo lectura para pruebas/automatización */
  window.__jupiterGames = {
    active: function () { return activeGame; },
    state: function () {
      return {
        active: activeGame,
        board: board.slice(),
        score: score2048,
        best: best2048,
        over: over2048,
        won: won2048,
        snake: {
          body: snake.body.map(function (p) { return { x: p.x, y: p.y }; }),
          dir: { x: snake.dir.x, y: snake.dir.y },
          nextDir: { x: snake.nextDir.x, y: snake.nextDir.y },
          score: snake.score,
          best: snake.best,
          running: snake.running,
          paused: snake.paused,
          over: snake.over,
          won: snake.won
        }
      };
    },
    move: function (dir) { return move2048(dir); },
    new2048: new2048
  };
})();
"#;

/// Genera el HTML de la página de juegos (función pura para pruebas).
pub fn render_page(cfg: &Config, brand_tag: &str) -> String {
    let mut html = String::with_capacity(16_000);
    html.push_str(&crate::page_theme::page_start_config(TITLE, PAGE_CSS, cfg));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str("<header class=\"games-head\"><div><p class=\"eyebrow\">Arcade offline</p><h1>Juegos</h1><p class=\"subtitle\">2048 y Serpiente · sin red, sin instalar nada</p></div></header>");
    html.push_str("<div class=\"tabs\" role=\"tablist\" aria-label=\"Juegos\"><button type=\"button\" class=\"tab on\" data-game=\"2048\" role=\"tab\" aria-selected=\"true\">2048</button><button type=\"button\" class=\"tab\" data-game=\"snake\" role=\"tab\" aria-selected=\"false\">Serpiente</button></div>");

    html.push_str("<section class=\"play-card panel on\" id=\"game-2048\" role=\"tabpanel\" aria-label=\"2048\"><div class=\"game-top\"><div class=\"scores\"><div class=\"score\"><span>Puntos</span><strong id=\"score-2048\">0</strong></div><div class=\"score\"><span>Récord</span><strong id=\"best-2048\">0</strong></div></div><div class=\"actions\"><button type=\"button\" class=\"btn primary\" id=\"new-2048\">Nuevo juego</button></div></div><div class=\"game-area\"><div class=\"board2048\" id=\"board-2048\" aria-label=\"Tablero 2048\"></div><aside class=\"side\"><p class=\"status\" id=\"status-2048\">Cargando…</p><p class=\"hints-game\"><kbd>←</kbd> <kbd>↑</kbd> <kbd>↓</kbd> <kbd>→</kbd> o <kbd>W</kbd><kbd>A</kbd><kbd>S</kbd><kbd>D</kbd> para deslizar. Junta números iguales hasta llegar a 2048.</p></aside></div></section>");

    html.push_str("<section class=\"play-card panel\" id=\"game-snake\" role=\"tabpanel\" aria-label=\"Serpiente\"><div class=\"game-top\"><div class=\"scores\"><div class=\"score\"><span>Puntos</span><strong id=\"score-snake\">0</strong></div><div class=\"score\"><span>Récord</span><strong id=\"best-snake\">0</strong></div></div><div class=\"actions\"><button type=\"button\" class=\"btn primary\" id=\"snake-toggle\">Iniciar</button><button type=\"button\" class=\"btn\" id=\"snake-reset\">Reiniciar</button></div></div><div class=\"game-area\"><canvas id=\"snake-canvas\" width=\"420\" height=\"420\" aria-label=\"Tablero Serpiente\"></canvas><aside class=\"side\"><p class=\"status\" id=\"status-snake\">Pulsa Iniciar o Espacio</p><p class=\"hints-game\"><kbd>←</kbd> <kbd>↑</kbd> <kbd>↓</kbd> <kbd>→</kbd> o <kbd>W</kbd><kbd>A</kbd><kbd>S</kbd><kbd>D</kbd> para girar. <kbd>Espacio</kbd> para pausar o continuar.</p></aside></div></section>");

    html.push_str("<p class=\"offline-note\">Todo corre localmente en esta pestaña: sin conexión, sin recursos externos y sin procesos extra. Abre esta página con <kbd>Ctrl</kbd>+<kbd>K</kbd> → Juegos.</p>");
    html.push_str("</main><script>");
    html.push_str(SCRIPT);
    html.push_str("</script></body></html>");
    html
}

/// URL `data:` de la página de juegos.
pub fn page_url(cfg: &Config, brand_tag: &str) -> String {
    crate::html::data_url(&render_page(cfg, brand_tag))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_includes_both_games_controls_and_offline_script() {
        let html = render_page(&Config::default(), "Rust · CEF");
        assert!(html.contains("<title>Juegos</title>"));
        assert!(html.contains("data-game=\"2048\""));
        assert!(html.contains("data-game=\"snake\""));
        assert!(html.contains("id=\"board-2048\""));
        assert!(html.contains("id=\"new-2048\""));
        assert!(html.contains("id=\"snake-canvas\""));
        assert!(html.contains("id=\"snake-toggle\""));
        assert!(html.contains("id=\"snake-reset\""));
        assert!(html.contains("__jupiterGames"));
        assert!(html.contains("visibilitychange"));
        assert!(html.contains("Arcade offline"));
        assert!(!html.contains("http://"));
        assert!(!html.contains("https://"));
    }

    #[test]
    fn page_url_is_data_url() {
        let url = page_url(&Config::default(), "Rust · CEF");
        assert!(url.starts_with("data:text/html;charset=utf-8,"));
        assert!(!url.contains(' '));
    }

    #[test]
    fn render_applies_config_theme_and_brand_tag() {
        let mut cfg = Config::default();
        cfg.accent = "blue".to_string();
        cfg.page_theme = "ocean".to_string();
        let html = render_page(&cfg, "Rust · Servo");
        assert!(html.contains("Rust · Servo"));
        assert!(!html.contains("Rust · CEF"));
        assert!(html.contains(&crate::page_theme::accent_by_id("blue").accent.to_string()));
        assert!(html.contains("#06111a"));
    }
}
