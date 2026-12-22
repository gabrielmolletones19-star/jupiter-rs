//! Página interna de juegos offline (`Juegos`): 2048, Serpiente y Doom (raycaster propio).
//!
//! HTML/CSS/JS autocontenido (sin red, sin recursos externos ni servidor). Se abre bajo
//! demanda en una pestaña desde la paleta (`Ctrl+K` → Juegos) y solo consume CPU mientras
//! se juega: 2048 es dirigido por eventos, Serpiente detiene su temporizador al pausar,
//! terminar o cambiar de juego/pestaña, y Doom (motor raycasting propio en canvas 2D, sin
//! assets ni código de terceros) solo mantiene su `requestAnimationFrame` mientras su
//! pestaña está activa y el documento visible.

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
#doom-canvas{display:block;width:min(640px,86vw);aspect-ratio:16/10;height:auto;border-radius:18px;border:1px solid var(--border);background:#0b0e15;box-shadow:var(--shadow);touch-action:none;cursor:crosshair;image-rendering:pixelated}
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
  var T = window.__JUPITER_I18N || {};
  function tx(k, fb) { return T[k] || fb; }
  function tf(k, fb, args) {
    var s = tx(k, fb);
    for (var i = 0; i < args.length; i++) s = s.split('{' + i + '}').join(String(args[i]));
    return s;
  }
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
    setStatus2048(tx('games.js.start_2048', 'Desliza con flechas o WASD para unir números iguales.'));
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
      setStatus2048(tx('games.js.win_2048', '¡Llegaste a 2048! Puedes seguir jugando.'), 'win');
    }
    addRandomTile();
    over2048 = !hasMoves2048();
    if (over2048) setStatus2048(tx('games.js.over_2048', 'Sin movimientos posibles. Pulsa «Nuevo juego».'), 'over');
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
    if (btn) btn.textContent = snake.running ? tx('games.pause', 'Pausar') : (snake.over ? tx('games.restart', 'Reiniciar') : (snake.paused ? tx('games.resume', 'Reanudar') : tx('games.start', 'Iniciar')));
    if (st) {
      var text = snake.over ? tx('games.js.snake_over', 'Fin de la partida. Pulsa Reiniciar o Espacio.') : (snake.running ? tx('games.js.snake_running', 'En marcha') : (snake.paused ? tx('games.js.snake_paused', 'En pausa') : tx('games.js.snake_idle', 'Pulsa Iniciar o Espacio')));
      if (snake.won) text = tx('games.js.snake_won', '¡Serpiente completa! Increíble.');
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

  /* ================= Doom (raycaster propio, sin assets) ================= */
  var DOOM_MAP = [
    "1111111111111111",
    "1000000000000001",
    "1000100110011001",
    "1001100110011001",
    "1000000000000001",
    "1000000000000001",
    "1001100010011001",
    "1001100110011001",
    "1000000000000001",
    "1000000000000001",
    "1001100110010001",
    "1001100110011001",
    "1000000000000001",
    "1000000000000001",
    "1000000000000001",
    "1111111111111111"
  ];
  var DOOM_STARTS = [[7.5, 1.5], [4.5, 4.5], [9.5, 8.5], [6.5, 13.5], [13.5, 12.5]];
  var doom = {
    canvas: $('doom-canvas'), ctx: null, W: 480, H: 300,
    running: false, paused: false, over: false, won: false,
    keys: {}, timer: 0, last: 0, frame: 0, starts: 0, fireCooldown: 0, hurtCooldown: 0, flash: 0, hurtFlash: 0,
    px: 1.5, py: 1.5, angle: 0, health: 100, ammo: 40, score: 0,
    enemies: [],
    zbuf: [],
    sprite: null
  };
  function doomActive() { return activeGame === 'doom'; }
  function doomCell(mx, my) {
    if (my < 0 || my >= DOOM_MAP.length) return '1';
    var row = DOOM_MAP[my];
    if (mx < 0 || mx >= row.length) return '1';
    return row.charAt(mx);
  }
  function doomSolid(x, y) { return doomCell(Math.floor(x), Math.floor(y)) !== '0'; }
  function doomBlocked(x, y, r) {
    return doomSolid(x - r, y - r) || doomSolid(x + r, y - r) || doomSolid(x - r, y + r) || doomSolid(x + r, y + r);
  }
  function doomLineClear(x1, y1, x2, y2) {
    var dx = x2 - x1, dy = y2 - y1;
    var steps = Math.ceil(Math.sqrt(dx * dx + dy * dy) / 0.08);
    for (var i = 1; i < steps; i++) {
      var t = i / steps;
      if (doomSolid(x1 + dx * t, y1 + dy * t)) return false;
    }
    return true;
  }
  function doomHud() {
    var h = $('doom-health'), a = $('doom-ammo'), s = $('doom-score');
    if (h) h.textContent = String(Math.max(0, doom.health));
    if (a) a.textContent = String(Math.max(0, doom.ammo));
    if (s) s.textContent = String(doom.score);
  }
  function doomSetStatus(text, kind) {
    var el = $('status-doom');
    if (!el) return;
    el.textContent = text;
    el.className = 'status' + (kind ? ' ' + kind : '');
  }
  function doomSpriteCanvas() {
    var c = document.createElement('canvas');
    c.width = 64; c.height = 64;
    var g = c.getContext('2d');
    g.fillStyle = '#7a1f1f';
    g.beginPath(); g.ellipse(32, 42, 18, 20, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#a83232';
    g.beginPath(); g.ellipse(32, 20, 13, 12, 0, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#e8d9c0';
    g.beginPath(); g.moveTo(21, 12); g.lineTo(13, 2); g.lineTo(26, 10); g.closePath(); g.fill();
    g.beginPath(); g.moveTo(43, 12); g.lineTo(51, 2); g.lineTo(38, 10); g.closePath(); g.fill();
    g.fillStyle = '#ffd24a';
    g.beginPath(); g.arc(26, 19, 3, 0, Math.PI * 2); g.arc(38, 19, 3, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#1a0505';
    g.beginPath(); g.arc(26, 19, 1.3, 0, Math.PI * 2); g.arc(38, 19, 1.3, 0, Math.PI * 2); g.fill();
    g.fillStyle = '#2a0505'; g.fillRect(24, 26, 16, 5);
    g.fillStyle = '#ffffff';
    for (var i = 0; i < 4; i++) g.fillRect(25 + i * 4, 26, 2, 3);
    g.fillStyle = '#8f2626';
    g.fillRect(6, 36, 10, 7); g.fillRect(48, 36, 10, 7);
    return c;
  }
  function doomReset() {
    doom.px = 1.5; doom.py = 1.5; doom.angle = 0;
    doom.health = 100; doom.ammo = 40; doom.score = 0;
    doom.over = false; doom.won = false; doom.paused = false;
    doom.fireCooldown = 0; doom.hurtCooldown = 0; doom.flash = 0; doom.hurtFlash = 0;
    doom.keys = {};
    doom.enemies = [];
    for (var i = 0; i < DOOM_STARTS.length; i++) {
      doom.enemies.push({ x: DOOM_STARTS[i][0], y: DOOM_STARTS[i][1], hp: 100, alive: true, hit: 0 });
    }
    doomSetStatus(tx('games.doom_initial', 'Elimina a los 5 demonios del laberinto.'), '');
    doomHud();
    var tb = $('doom-toggle');
    if (tb) tb.textContent = tx('games.pause', 'Pausar');
    if (doom.ctx) doomRender();
    if (doomActive()) doomResume();
  }
  function doomStopLoop() {
    doom.running = false;
    if (doom.timer) { clearTimeout(doom.timer); doom.timer = 0; }
  }
  function doomResume() {
    if (doom.running || !doomActive() || document.hidden) return;
    if (doom.paused || doom.over || doom.won) return;
    if (!doom.ctx) return;
    doom.running = true;
    doom.starts++;
    doom.last = performance.now();
    doom.timer = setTimeout(doomLoop, 16);
  }
  function doomToggle() {
    if (doom.over || doom.won) { doomReset(); return; }
    if (doom.paused) {
      doom.paused = false;
      doomSetStatus(tx('games.js.doom_dodge', '¡A por ellos!'), '');
      var tb = $('doom-toggle');
      if (tb) tb.textContent = tx('games.pause', 'Pausar');
      doomResume();
    } else {
      doom.paused = true;
      doomStopLoop();
      doomSetStatus(tx('games.js.doom_paused', 'En pausa.'), '');
      var tb2 = $('doom-toggle');
      if (tb2) tb2.textContent = tx('games.continue', 'Continuar');
    }
  }
  function doomKey(e, down) {
    var k = e.key;
    var lk = k ? k.toLowerCase() : k;
    if (lk === ' ' || k === 'Spacebar') {
      if (down && !e.repeat) { e.preventDefault(); doomShoot(); }
      return;
    }
    var names = { w: 1, a: 1, s: 1, d: 1, arrowup: 1, arrowdown: 1, arrowleft: 1, arrowright: 1 };
    if (names[lk]) {
      e.preventDefault();
      if (down) doom.keys[lk] = true; else delete doom.keys[lk];
    }
  }
  function doomShoot() {
    if (!doomActive() || doom.paused || doom.over || doom.won) return false;
    if (doom.fireCooldown > 0) return false;
    if (doom.ammo <= 0) { doomSetStatus(tx('games.js.doom_no_ammo', 'Sin munición. Pulsa Reiniciar.'), 'over'); return false; }
    doom.ammo--;
    doom.fireCooldown = 0.32;
    doom.flash = 0.12;
    var dirX = Math.cos(doom.angle), dirY = Math.sin(doom.angle);
    var best = null, bestDist = 1e9;
    for (var i = 0; i < doom.enemies.length; i++) {
      var en = doom.enemies[i];
      if (!en.alive) continue;
      var dx = en.x - doom.px, dy = en.y - doom.py;
      var dist = Math.sqrt(dx * dx + dy * dy);
      if (dist > 10 || dist >= bestDist) continue;
      var dot = (dx * dirX + dy * dirY) / (dist || 1);
      if (dot < 0.985) continue;
      if (!doomLineClear(doom.px, doom.py, en.x, en.y)) continue;
      best = en; bestDist = dist;
    }
    if (best) {
      best.hp -= 50;
      best.hit = 0.18;
      if (best.hp <= 0) {
        best.alive = false;
        doom.score += 100;
        var left = 0;
        for (var j = 0; j < doom.enemies.length; j++) if (doom.enemies[j].alive) left++;
        if (left === 0) {
          doom.won = true;
          doomSetStatus(tf('games.js.doom_win', '¡Zona despejada! Puntos: {0}', [doom.score]), 'win');
          doomStopLoop();
        }
      }
    }
    doomHud();
    return !!best;
  }
  function doomUpdate(dt) {
    if (doom.paused || doom.over || doom.won) return;
    if (doom.fireCooldown > 0) doom.fireCooldown -= dt;
    if (doom.hurtCooldown > 0) doom.hurtCooldown -= dt;
    if (doom.flash > 0) doom.flash -= dt;
    if (doom.hurtFlash > 0) doom.hurtFlash -= dt;
    var turn = 0, move = 0;
    if (doom.keys.a || doom.keys.arrowleft) turn -= 1;
    if (doom.keys.d || doom.keys.arrowright) turn += 1;
    if (doom.keys.w || doom.keys.arrowup) move += 1;
    if (doom.keys.s || doom.keys.arrowdown) move -= 1;
    doom.angle += turn * 2.3 * dt;
    if (move !== 0) {
      var step = 2.6 * dt * (move > 0 ? 1 : -0.75);
      var nx = doom.px + Math.cos(doom.angle) * step;
      var ny = doom.py + Math.sin(doom.angle) * step;
      if (!doomBlocked(nx, doom.py, 0.22)) doom.px = nx;
      if (!doomBlocked(doom.px, ny, 0.22)) doom.py = ny;
    }
    for (var i = 0; i < doom.enemies.length; i++) {
      var en = doom.enemies[i];
      if (!en.alive) continue;
      if (en.hit > 0) en.hit -= dt;
      var dx = doom.px - en.x, dy = doom.py - en.y;
      var dist = Math.sqrt(dx * dx + dy * dy);
      if (dist < 7 && doomLineClear(en.x, en.y, doom.px, doom.py)) {
        if (dist > 0.7) {
          var speed = 1.25 * dt;
          var ex = en.x + (dx / dist) * speed, ey = en.y + (dy / dist) * speed;
          if (!doomBlocked(ex, en.y, 0.25)) en.x = ex;
          if (!doomBlocked(en.x, ey, 0.25)) en.y = ey;
        } else if (doom.hurtCooldown <= 0) {
          doom.health -= 12;
          doom.hurtCooldown = 0.8;
          doom.hurtFlash = 0.25;
          if (doom.health <= 0) {
            doom.health = 0;
            doom.over = true;
            doomSetStatus(tx('games.js.doom_dead', 'Has caído. Pulsa Reiniciar para intentarlo otra vez.'), 'over');
            doomStopLoop();
          }
          doomHud();
        }
      }
    }
  }
  function doomRender() {
    if (!doom.ctx) return;
    var ctx = doom.ctx, W = doom.W, H = doom.H;
    ctx.fillStyle = '#141018'; ctx.fillRect(0, 0, W, H / 2);
    ctx.fillStyle = '#221a1a'; ctx.fillRect(0, H / 2, W, H / 2);
    var dirX = Math.cos(doom.angle), dirY = Math.sin(doom.angle);
    var planeX = -dirY * 0.66, planeY = dirX * 0.66;
    for (var x = 0; x < W; x++) {
      var cameraX = 2 * x / W - 1;
      var rdx = dirX + planeX * cameraX, rdy = dirY + planeY * cameraX;
      var mapX = Math.floor(doom.px), mapY = Math.floor(doom.py);
      var deltaX = rdx === 0 ? 1e30 : Math.abs(1 / rdx);
      var deltaY = rdy === 0 ? 1e30 : Math.abs(1 / rdy);
      var stepX, stepY, sideDistX, sideDistY;
      if (rdx < 0) { stepX = -1; sideDistX = (doom.px - mapX) * deltaX; } else { stepX = 1; sideDistX = (mapX + 1 - doom.px) * deltaX; }
      if (rdy < 0) { stepY = -1; sideDistY = (doom.py - mapY) * deltaY; } else { stepY = 1; sideDistY = (mapY + 1 - doom.py) * deltaY; }
      var side = 0, tile = '1', guard = 0;
      while (guard++ < 64) {
        if (sideDistX < sideDistY) { sideDistX += deltaX; mapX += stepX; side = 0; }
        else { sideDistY += deltaY; mapY += stepY; side = 1; }
        tile = doomCell(mapX, mapY);
        if (tile !== '0') break;
      }
      var perp = side === 0 ? (mapX - doom.px + (1 - stepX) / 2) / rdx : (mapY - doom.py + (1 - stepY) / 2) / rdy;
      if (perp < 0.05) perp = 0.05;
      doom.zbuf[x] = perp;
      var lineH = Math.floor(H / perp);
      var top = Math.floor((H - lineH) / 2);
      if (top < 0) top = 0;
      var bottom = top + lineH;
      if (bottom > H) bottom = H;
      var base = tile === '2' ? [96, 104, 128] : [156, 86, 58];
      var shade = Math.max(0.18, Math.min(1, 1 / (1 + perp * 0.22))) * (side ? 0.72 : 1);
      ctx.fillStyle = 'rgb(' + Math.floor(base[0] * shade) + ',' + Math.floor(base[1] * shade) + ',' + Math.floor(base[2] * shade) + ')';
      ctx.fillRect(x, top, 1, bottom - top);
      if (perp < 9) {
        ctx.fillStyle = 'rgba(0,0,0,0.16)';
        var band = Math.max(3, lineH / 8);
        for (var k = 0; k < 8; k += 2) {
          var by = top + Math.floor(k * band);
          if (by < bottom) ctx.fillRect(x, by, 1, Math.max(1, Math.floor(band * 0.5)));
        }
      }
    }
    var invDet = 1 / (planeX * dirY - dirX * planeY);
    var order = [];
    for (var i = 0; i < doom.enemies.length; i++) {
      var en = doom.enemies[i];
      if (!en.alive) continue;
      var ddx = en.x - doom.px, ddy = en.y - doom.py;
      var tx = invDet * (dirY * ddx - dirX * ddy);
      var ty = invDet * (-planeY * ddx + planeX * ddy);
      order.push({ en: en, dist: ddx * ddx + ddy * ddy, tx: tx, ty: ty });
    }
    order.sort(function (a, b) { return b.dist - a.dist; });
    if (!doom.sprite) doom.sprite = doomSpriteCanvas();
    for (var j = 0; j < order.length; j++) {
      var o = order[j];
      if (o.ty <= 0.25) continue;
      var sx = Math.floor((W / 2) * (1 + o.tx / o.ty));
      var sh = Math.floor((H / o.ty) * 0.72);
      var sw = Math.floor(sh * 0.8);
      if (sw < 2 || sh < 2) continue;
      var destY = Math.floor(H / 2 - sh / 2 + Math.floor(H / o.ty) * 0.08);
      var left = sx - Math.floor(sw / 2);
      ctx.globalAlpha = Math.max(0.35, Math.min(1, 1 / (1 + o.ty * 0.10)));
      if (o.en.hit > 0) ctx.globalAlpha = 1;
      for (var col = 0; col < sw; col++) {
        var screenX = left + col;
        if (screenX < 0 || screenX >= W) continue;
        if (o.ty >= doom.zbuf[screenX]) continue;
        var srcX = Math.floor(col * 64 / sw);
        ctx.drawImage(doom.sprite, srcX, 0, 1, 64, screenX, destY, 1, sh);
      }
      ctx.globalAlpha = 1;
    }
    if (doom.flash > 0) {
      ctx.fillStyle = 'rgba(255,200,90,' + Math.min(0.35, doom.flash * 2.4).toFixed(2) + ')';
      ctx.fillRect(0, 0, W, H);
    }
    if (doom.hurtFlash > 0) {
      ctx.fillStyle = 'rgba(255,60,60,' + Math.min(0.35, doom.hurtFlash).toFixed(2) + ')';
      ctx.fillRect(0, 0, W, H);
    }
    ctx.fillStyle = '#0c0a0e'; ctx.fillRect(W / 2 - 14, H - 44, 28, 44);
    ctx.fillStyle = '#3a3f52'; ctx.fillRect(W / 2 - 9, H - 58, 18, 22);
    ctx.fillStyle = '#c9cfdd'; ctx.fillRect(W / 2 - 3, H - 52, 6, 8);
    var m = 4, ox = W - 16 * m - 8, oy = 8;
    ctx.fillStyle = 'rgba(0,0,0,0.55)'; ctx.fillRect(ox - 2, oy - 2, 16 * m + 4, 16 * m + 4);
    for (var my = 0; my < 16; my++) for (var mx = 0; mx < 16; mx++) {
      var t = doomCell(mx, my);
      if (t === '0') continue;
      ctx.fillStyle = t === '2' ? '#6d7899' : '#9a5a3c';
      ctx.fillRect(ox + mx * m, oy + my * m, m, m);
    }
    for (var e2 = 0; e2 < doom.enemies.length; e2++) {
      if (!doom.enemies[e2].alive) continue;
      ctx.fillStyle = '#ff5a5a';
      ctx.fillRect(ox + Math.floor(doom.enemies[e2].x * m) - 1, oy + Math.floor(doom.enemies[e2].y * m) - 1, 3, 3);
    }
    ctx.fillStyle = '#7ee2a8';
    ctx.fillRect(ox + Math.floor(doom.px * m) - 1, oy + Math.floor(doom.py * m) - 1, 3, 3);
    ctx.fillStyle = 'rgba(255,255,255,0.8)';
    ctx.fillRect(W / 2 - 1, H / 2 - 8, 2, 5); ctx.fillRect(W / 2 - 1, H / 2 + 3, 2, 5);
    ctx.fillRect(W / 2 - 8, H / 2 - 1, 5, 2); ctx.fillRect(W / 2 + 3, H / 2 - 1, 5, 2);
    if (doom.over || doom.won) {
      ctx.fillStyle = 'rgba(0,0,0,0.55)'; ctx.fillRect(0, 0, W, H);
      ctx.textAlign = 'center';
      ctx.fillStyle = doom.won ? '#7ee2a8' : '#ff8b8b';
      ctx.font = 'bold 26px Segoe UI, sans-serif';
      ctx.fillText(doom.won ? tx('games.js.doom_overlay_win', '¡Zona despejada!') : tx('games.js.doom_overlay_dead', 'Has caído…'), W / 2, H / 2 - 8);
      ctx.fillStyle = '#e7e9f2';
      ctx.font = '13px Segoe UI, sans-serif';
      ctx.fillText(doom.won ? tf('games.js.doom_overlay_score', 'Puntos: {0}', [doom.score]) : tx('games.js.doom_overlay_retry', 'Pulsa Reiniciar para intentarlo otra vez'), W / 2, H / 2 + 20);
      ctx.textAlign = 'start';
    }
    doom.frame++;
  }
  function doomLoop() {
    if (!doom.running) return;
    if (!doomActive() || document.hidden) { doomStopLoop(); return; }
    var now = performance.now();
    var dt = Math.min(0.05, Math.max(0, (now - doom.last) / 1000));
    doom.last = now;
    doomUpdate(dt);
    doomRender();
    if (doom.running) doom.timer = setTimeout(doomLoop, 16);
  }

  /* ================= Pestañas y teclado ================= */
  function setActive(name) {
    if (name !== '2048' && name !== 'snake' && name !== 'doom') return;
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
    if (name === 'doom') doomResume(); else doomStopLoop();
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
  var doomToggleBtn = $('doom-toggle');
  if (doomToggleBtn) doomToggleBtn.addEventListener('click', function () {
    doomToggle();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  });
  var doomResetBtn = $('doom-reset');
  if (doomResetBtn) doomResetBtn.addEventListener('click', function () {
    doomReset();
    if (document.activeElement && document.activeElement.blur) document.activeElement.blur();
  });
  if (doom.canvas) doom.canvas.addEventListener('click', function () { doomShoot(); });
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
      return;
    }
    if (activeGame === 'doom') doomKey(e, true);
  });
  document.addEventListener('keyup', function (e) {
    if (activeGame === 'doom') doomKey(e, false);
  });
  document.addEventListener('visibilitychange', function () {
    if (document.hidden) {
      if (snake.running) pauseSnake();
      if (activeGame === 'doom') doomStopLoop();
    } else if (activeGame === 'doom') {
      doomResume();
    }
  });

  init2048Dom();
  new2048();
  resetSnake();
  if (doom.canvas) {
    doom.ctx = doom.canvas.getContext('2d');
    doom.zbuf = new Float32Array(doom.W);
  }
  doomReset();

  /* Hook de solo lectura para pruebas/automatización */
  window.__jupiterDoom = {
    state: function () {
      var alive = 0;
      for (var i = 0; i < doom.enemies.length; i++) if (doom.enemies[i].alive) alive++;
      return {
        x: doom.px, y: doom.py, angle: doom.angle,
        health: doom.health, ammo: doom.ammo, score: doom.score,
        running: doom.running, paused: doom.paused, over: doom.over, won: doom.won,
        frame: doom.frame, starts: doom.starts, keys: Object.keys(doom.keys).join(','), enemiesAlive: alive
      };
    },
    shoot: doomShoot,
    toggle: doomToggle,
    reset: doomReset,
    key: function (name, down) {
      var lk = String(name).toLowerCase();
      if (down) doom.keys[lk] = true; else delete doom.keys[lk];
    }
  };
  window.__jupiterGames = {
    active: function () { return activeGame; },
    show: function (name) { setActive(name); },
    state: function () {
      return {
        active: activeGame,
        doom: window.__jupiterDoom.state(),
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

const GAMES_JS_KEYS: &[&str] = &[
    "games.js.start_2048",
    "games.js.win_2048",
    "games.js.over_2048",
    "games.pause",
    "games.restart",
    "games.resume",
    "games.start",
    "games.js.snake_over",
    "games.js.snake_running",
    "games.js.snake_paused",
    "games.js.snake_idle",
    "games.js.snake_won",
    "games.doom_initial",
    "games.continue",
    "games.js.doom_dodge",
    "games.js.doom_paused",
    "games.js.doom_no_ammo",
    "games.js.doom_win",
    "games.js.doom_dead",
    "games.js.doom_overlay_win",
    "games.js.doom_overlay_dead",
    "games.js.doom_overlay_score",
    "games.js.doom_overlay_retry",
];

/// Genera el HTML de la página de juegos (función pura para pruebas).
pub fn render_page(cfg: &Config, brand_tag: &str) -> String {
    let lang = cfg.lang();
    let tr = |key: &'static str| -> &'static str { crate::i18n::t(lang, key) };
    let mut html = String::with_capacity(16_000);
    html.push_str(&crate::page_theme::page_start_config(
        tr("games.title"),
        PAGE_CSS,
        cfg,
    ));
    html.push_str("<body><main class=\"shell\">");
    html.push_str(&crate::page_theme::brand(brand_tag));
    html.push_str(&format!(
        "<header class=\"games-head\"><div><p class=\"eyebrow\">{}</p><h1>{}</h1><p class=\"subtitle\">{}</p></div></header>",
        tr("games.eyebrow"),
        tr("games.title"),
        tr("games.subtitle")
    ));
    html.push_str(&format!(
        "<div class=\"tabs\" role=\"tablist\" aria-label=\"{}\"><button type=\"button\" class=\"tab on\" data-game=\"2048\" role=\"tab\" aria-selected=\"true\">2048</button><button type=\"button\" class=\"tab\" data-game=\"snake\" role=\"tab\" aria-selected=\"false\">{}</button><button type=\"button\" class=\"tab\" data-game=\"doom\" role=\"tab\" aria-selected=\"false\">Doom</button></div>",
        tr("games.tabs_aria"),
        tr("games.tab_snake")
    ));

    html.push_str(&format!(
        "<section class=\"play-card panel on\" id=\"game-2048\" role=\"tabpanel\" aria-label=\"2048\"><div class=\"game-top\"><div class=\"scores\"><div class=\"score\"><span>{pts}</span><strong id=\"score-2048\">0</strong></div><div class=\"score\"><span>{best}</span><strong id=\"best-2048\">0</strong></div></div><div class=\"actions\"><button type=\"button\" class=\"btn primary\" id=\"new-2048\">{new_game}</button></div></div><div class=\"game-area\"><div class=\"board2048\" id=\"board-2048\" aria-label=\"{board}\"></div><aside class=\"side\"><p class=\"status\" id=\"status-2048\">{loading}</p><p class=\"hints-game\">{hints}</p></aside></div></section>",
        pts = tr("games.points"),
        best = tr("games.best"),
        new_game = tr("games.new_game"),
        board = tr("games.board_2048_aria"),
        loading = tr("games.loading"),
        hints = tr("games.hints_2048")
    ));

    html.push_str(&format!(
        "<section class=\"play-card panel\" id=\"game-snake\" role=\"tabpanel\" aria-label=\"{snake}\"><div class=\"game-top\"><div class=\"scores\"><div class=\"score\"><span>{pts}</span><strong id=\"score-snake\">0</strong></div><div class=\"score\"><span>{best}</span><strong id=\"best-snake\">0</strong></div></div><div class=\"actions\"><button type=\"button\" class=\"btn primary\" id=\"snake-toggle\">{start}</button><button type=\"button\" class=\"btn\" id=\"snake-reset\">{restart}</button></div></div><div class=\"game-area\"><canvas id=\"snake-canvas\" width=\"420\" height=\"420\" aria-label=\"{board}\"></canvas><aside class=\"side\"><p class=\"status\" id=\"status-snake\">{initial}</p><p class=\"hints-game\">{hints}</p></aside></div></section>",
        snake = tr("games.tab_snake"),
        pts = tr("games.points"),
        best = tr("games.best"),
        start = tr("games.start"),
        restart = tr("games.restart"),
        board = tr("games.board_snake_aria"),
        initial = tr("games.snake_initial"),
        hints = tr("games.hints_snake")
    ));

    html.push_str(&format!(
        "<section class=\"play-card panel\" id=\"game-doom\" role=\"tabpanel\" aria-label=\"Doom\"><div class=\"game-top\"><div class=\"scores\"><div class=\"score\"><span>{health}</span><strong id=\"doom-health\">100</strong></div><div class=\"score\"><span>{ammo}</span><strong id=\"doom-ammo\">40</strong></div><div class=\"score\"><span>{pts}</span><strong id=\"doom-score\">0</strong></div></div><div class=\"actions\"><button type=\"button\" class=\"btn primary\" id=\"doom-toggle\">{pause}</button><button type=\"button\" class=\"btn\" id=\"doom-reset\">{restart}</button></div></div><div class=\"game-area\"><canvas id=\"doom-canvas\" width=\"480\" height=\"300\" aria-label=\"{canvas}\"></canvas><aside class=\"side\"><p class=\"status\" id=\"status-doom\">{initial}</p><p class=\"hints-game\">{hints}</p></aside></div></section>",
        health = tr("games.health"),
        ammo = tr("games.ammo"),
        pts = tr("games.points"),
        pause = tr("games.pause"),
        restart = tr("games.restart"),
        canvas = tr("games.doom_canvas_aria"),
        initial = tr("games.doom_initial"),
        hints = tr("games.hints_doom")
    ));

    html.push_str(&format!(
        "<p class=\"offline-note\">{}</p>",
        tr("games.offline_note")
    ));
    html.push_str("</main>");
    html.push_str(&crate::i18n::js_bundle(lang, GAMES_JS_KEYS));
    html.push_str("<script>");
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
        assert!(html.contains("data-game=\"doom\""));
        assert!(html.contains("id=\"doom-canvas\""));
        assert!(html.contains("id=\"doom-toggle\""));
        assert!(html.contains("id=\"doom-reset\""));
        assert!(html.contains("id=\"status-doom\""));
        assert!(html.contains("__jupiterDoom"));
        assert!(html.contains("DOOM_MAP"));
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
        let cfg = Config {
            accent: "blue".to_string(),
            page_theme: "ocean".to_string(),
            ..Config::default()
        };
        let html = render_page(&cfg, "Rust · Servo");
        assert!(html.contains("Rust · Servo"));
        assert!(!html.contains("Rust · CEF"));
        assert!(html.contains(&crate::page_theme::accent_by_id("blue").accent.to_string()));
        assert!(html.contains("#06111a"));
    }

    #[test]
    fn renders_translated_for_english_and_russian() {
        let mut cfg = Config {
            language: "en".to_string(),
            ..Config::default()
        };
        let html = render_page(&cfg, "CEF");
        assert!(html.contains("<title>Games</title>"));
        assert!(html.contains("New game"));
        assert!(html.contains("Offline arcade"));
        assert!(html.contains("\"games.js.snake_won\":\"Snake complete! Amazing.\""));
        assert!(html.contains("\"games.pause\":\"Pause\""));
        cfg.language = "ru".to_string();
        let ru = render_page(&cfg, "CEF");
        assert!(ru.contains("<title>Игры</title>"));
        assert!(ru.contains("Новая игра"));
        assert!(ru.contains("\"games.js.doom_no_ammo\":\"Нет патронов. Нажмите «Заново».\""));
        for lang in crate::i18n::LANGUAGES {
            let keys = crate::i18n::catalog_keys(lang.code);
            for key in GAMES_JS_KEYS {
                assert!(keys.contains(*key), "falta {key} en {}", lang.code);
            }
        }
    }
}
