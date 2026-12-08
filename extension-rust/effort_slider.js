(function () {
  "use strict";

  var LEVELS = [
    { key: "Low", label: "Low", sub: "" },
    { key: "Medium", label: "Medium", sub: "Recommended" },
    { key: "High", label: "High", sub: "" }
  ];

  var ACCENT = "#FF7A1A";
  var GLINT = "#FF9E4D";
  var ICE = "#EFF8FF";
  var THUMB_W = 46;
  var THUMB_H = 26;
  var PAD = 4;

  var instances = new WeakMap();

  function normalizeLevel(lvl) {
    var s = String(lvl || "").trim().toLowerCase();
    if (s === "low") return 0;
    if (s === "high") return 2;
    return 1;
  }

  function prefersReducedMotion() {
    return (
      typeof window !== "undefined" &&
      window.matchMedia &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches
    );
  }

  function clamp(v, lo, hi) {
    return Math.max(lo, Math.min(hi, v));
  }

  function buildLattice(w, h) {
    var dots = [];
    var step = 6;
    var r = 1.05;
    for (var y = 4; y <= h - 4; y += step) {
      for (var x = 6; x <= w - 6; x += step) {
        dots.push({ x: x, y: y, r: r, phase: (x * 0.13 + y * 0.21) % (Math.PI * 2) });
      }
    }
    return dots;
  }

  function mount(container, initialLevel, onChange) {
    if (!container) return;

    var prev = instances.get(container);
    if (prev && typeof prev.destroy === "function") {
      prev.destroy();
    }

    container.innerHTML = "";

    var root = document.createElement("div");
    root.className = "flow-effort-root";

    var header = document.createElement("div");
    header.className = "flow-effort-header";

    var title = document.createElement("span");
    title.className = "field-label flow-effort-title";
    title.textContent = "THINKING EFFORT";

    var wheelWrap = document.createElement("div");
    wheelWrap.className = "flow-effort-wheel-wrap";
    wheelWrap.setAttribute("aria-live", "polite");

    var wheel = document.createElement("div");
    wheel.className = "flow-effort-wheel";

    var wheelItems = LEVELS.map(function (lvl, idx) {
      var item = document.createElement("div");
      item.className = "flow-effort-wheel-item" + (idx === 2 ? " is-high" : "");
      var nameSpan = document.createElement("span");
      nameSpan.className = "flow-effort-wheel-name";
      nameSpan.textContent = lvl.label;
      item.appendChild(nameSpan);
      if (lvl.sub) {
        var subSpan = document.createElement("span");
        subSpan.className = "flow-effort-wheel-sub";
        subSpan.textContent = lvl.sub;
        item.appendChild(subSpan);
      }
      wheel.appendChild(item);
      return item;
    });

    wheelWrap.appendChild(wheel);
    header.appendChild(title);
    header.appendChild(wheelWrap);

    var trackWrap = document.createElement("div");
    trackWrap.className = "flow-effort-track";
    trackWrap.setAttribute("role", "slider");
    trackWrap.setAttribute("tabindex", "0");
    trackWrap.setAttribute("aria-label", "Thinking effort");
    trackWrap.setAttribute("aria-valuemin", "0");
    trackWrap.setAttribute("aria-valuemax", "2");

    var canvas = document.createElement("canvas");
    canvas.className = "flow-effort-canvas";
    canvas.setAttribute("aria-hidden", "true");

    var stopsRow = document.createElement("div");
    stopsRow.className = "flow-effort-stops";

    var stopDots = LEVELS.map(function (lvl, idx) {
      var btn = document.createElement("button");
      btn.type = "button";
      btn.className = "flow-effort-stop-btn";
      btn.setAttribute("aria-label", lvl.label + " thinking effort");
      btn.setAttribute("tabindex", "-1");
      var dot = document.createElement("span");
      dot.className = "flow-effort-stop-dot";
      btn.appendChild(dot);
      btn.addEventListener("pointerdown", function (e) {
        e.stopPropagation();
      });
      btn.addEventListener("click", function (e) {
        e.stopPropagation();
        selectIndex(idx, true);
      });
      stopsRow.appendChild(btn);
      return btn;
    });

    var thumb = document.createElement("div");
    thumb.className = "flow-effort-thumb";

    var thumbGrip = document.createElement("span");
    thumbGrip.className = "flow-effort-thumb-grip";
    thumb.appendChild(thumbGrip);

    trackWrap.appendChild(canvas);
    trackWrap.appendChild(stopsRow);
    trackWrap.appendChild(thumb);

    var labelsRow = document.createElement("div");
    labelsRow.className = "flow-effort-labels";
    var labelBtns = LEVELS.map(function (lvl, idx) {
      var b = document.createElement("button");
      b.type = "button";
      b.className = "flow-effort-label-btn";
      b.textContent = lvl.label;
      b.addEventListener("click", function () {
        selectIndex(idx, true);
      });
      labelsRow.appendChild(b);
      return b;
    });

    root.appendChild(header);
    root.appendChild(trackWrap);
    root.appendChild(labelsRow);
    container.appendChild(root);

    var ctx = canvas.getContext("2d");
    var currentIndex = normalizeLevel(initialLevel);
    var pos = currentIndex / 2; // normalized 0..1
    var vel = 0;
    var target = pos;
    var dragging = false;
    var dragStartX = 0;
    var dragStartPos = 0;
    var glideActive = false;
    var glideFrom = pos;
    var glideTo = pos;
    var glideT = 0;

    var trackW = 240;
    var trackH = 34;
    var dpr = Math.min(window.devicePixelRatio || 1, 2);
    var lattice = [];
    var trailEnergy = currentIndex === 2 ? 1 : 0;
    var sparks = [];
    var ripples = [];
    var lastTime = performance.now();
    var rafId = 0;
    var destroyed = false;

    function measure() {
      var w = trackWrap.clientWidth;
      var h = trackWrap.clientHeight || 34;
      if (w > 20) {
        trackW = w;
        trackH = h;
        dpr = Math.min(window.devicePixelRatio || 1, 2);
        canvas.width = Math.round(trackW * dpr);
        canvas.height = Math.round(trackH * dpr);
        lattice = buildLattice(trackW, trackH);
      }
    }

    function thumbTravel() {
      return Math.max(1, trackW - THUMB_W - PAD * 2);
    }

    function xForNorm(n) {
      return PAD + clamp(n, 0, 1) * thumbTravel();
    }

    function normForX(clientX) {
      var rect = trackWrap.getBoundingClientRect();
      var localX = clientX - rect.left - PAD - THUMB_W / 2;
      return clamp(localX / Math.max(1, rect.width - THUMB_W - PAD * 2), 0, 1);
    }

    function spawnArrivalEffects(idx) {
      if (prefersReducedMotion()) return;
      var cx = xForNorm(idx / 2) + THUMB_W / 2;
      var cy = trackH / 2;
      ripples.push({ x: cx, y: cy, r: 8, maxR: idx === 2 ? 48 : 30, alpha: idx === 2 ? 0.85 : 0.45 });
      if (idx === 2) {
        trailEnergy = 1.0;
        for (var i = 0; i < 14; i++) {
          var ang = (Math.PI * 2 * i) / 14 + (Math.random() - 0.5) * 0.3;
          var spd = 45 + Math.random() * 85;
          sparks.push({
            x: cx,
            y: cy,
            vx: Math.cos(ang) * spd,
            vy: Math.sin(ang) * spd * 0.55,
            life: 1.0,
            decay: 1.6 + Math.random() * 0.9,
            size: 1.3 + Math.random() * 1.4,
            hot: i % 3 === 0
          });
        }
      }
    }

    function updateUI(idx) {
      trackWrap.setAttribute("aria-valuenow", String(idx));
      trackWrap.setAttribute("aria-valuetext", LEVELS[idx].label);
      root.setAttribute("data-level", LEVELS[idx].key.toLowerCase());

      wheel.style.transform = "translateY(" + -idx * 22 + "px)";
      for (var i = 0; i < wheelItems.length; i++) {
        var diff = Math.abs(i - idx);
        wheelItems[i].classList.toggle("active", i === idx);
        wheelItems[i].style.opacity = i === idx ? "1" : "0.18";
        wheelItems[i].style.transform =
          "perspective(240px) rotateX(" + (i - idx) * -28 + "deg) scale(" + (diff === 0 ? 1 : 0.86) + ")";
      }

      for (var j = 0; j < stopDots.length; j++) {
        stopDots[j].classList.toggle("active", j === idx);
        stopDots[j].classList.toggle("passed", j <= idx);
      }

      for (var k = 0; k < labelBtns.length; k++) {
        labelBtns[k].classList.toggle("active", k === idx);
        labelBtns[k].classList.toggle("is-high", k === 2 && idx === 2);
      }

      thumb.classList.toggle("is-high", idx === 2);
    }

    function selectIndex(idx, emit) {
      idx = clamp(Math.round(idx), 0, 2);
      var changed = idx !== currentIndex;
      currentIndex = idx;
      target = idx / 2;

      if (prefersReducedMotion()) {
        pos = target;
        vel = 0;
        glideActive = false;
      } else if (changed) {
        glideActive = true;
        glideFrom = pos;
        glideTo = target;
        glideT = 0;
        spawnArrivalEffects(idx);
      }

      updateUI(idx);
      ensureLoop();

      if (emit && changed && typeof onChange === "function") {
        onChange(LEVELS[idx].key);
      }
    }

    function springStep(dt) {
      if (glideActive) {
        glideT += dt * 7.5;
        if (glideT >= 1) {
          glideActive = false;
          pos = glideTo;
          vel = (glideTo - glideFrom) * 2.2;
        } else {
          var ease = 1 - Math.pow(1 - glideT, 3);
          pos = glideFrom + (glideTo - glideFrom) * ease;
        }
        return true;
      }

      var stiffness = 320;
      var damping = 22;
      var force = (target - pos) * stiffness;
      var accel = force - vel * damping;
      vel += accel * dt;
      pos += vel * dt;

      if (Math.abs(target - pos) < 0.0008 && Math.abs(vel) < 0.002) {
        pos = target;
        vel = 0;
        return false;
      }
      return true;
    }

    function drawTrail(nowSec) {
      if (!ctx) return;
      var thumbCenter = xForNorm(pos) + THUMB_W / 2;
      var targetTrail = currentIndex === 2 || dragging ? 0.9 : 0.25;
      trailEnergy += (targetTrail - trailEnergy) * 0.08;

      for (var i = 0; i < lattice.length; i++) {
        var d = lattice[i];
        var dist = thumbCenter - d.x;
        var inWake = d.x <= thumbCenter + 14;
        if (!inWake && currentIndex < 2) continue;

        var wave = 0.5 + 0.5 * Math.sin(nowSec * 3.8 - d.x * 0.07 + d.phase);
        var prox = Math.max(0, 1 - Math.abs(dist) / 135);
        var alpha = 0.04;

        if (currentIndex === 2) {
          alpha = (0.14 + 0.42 * prox + 0.14 * wave) * trailEnergy;
        } else if (d.x <= thumbCenter) {
          alpha = 0.08 + 0.22 * prox;
        }

        if (alpha <= 0.02) continue;
        ctx.beginPath();
        ctx.arc(d.x, d.y, d.r + (currentIndex === 2 ? prox * 0.55 : 0), 0, Math.PI * 2);
        ctx.fillStyle =
          currentIndex === 2 && wave > 0.72
            ? "rgba(255, 158, 77, " + alpha.toFixed(3) + ")"
            : "rgba(255, 122, 26, " + alpha.toFixed(3) + ")";
        ctx.fill();
      }
    }

    function drawEffects(dt) {
      if (!ctx) return;

      for (var i = ripples.length - 1; i >= 0; i--) {
        var rp = ripples[i];
        rp.r += dt * 115;
        rp.alpha -= dt * 1.9;
        if (rp.alpha <= 0 || rp.r >= rp.maxR) {
          ripples.splice(i, 1);
          continue;
        }
        ctx.beginPath();
        ctx.arc(rp.x, rp.y, rp.r, 0, Math.PI * 2);
        ctx.strokeStyle = "rgba(255, 122, 26, " + rp.alpha.toFixed(3) + ")";
        ctx.lineWidth = 1.4;
        ctx.stroke();
      }

      for (var j = sparks.length - 1; j >= 0; j--) {
        var sp = sparks[j];
        sp.x += sp.vx * dt;
        sp.y += sp.vy * dt;
        sp.vx *= 0.94;
        sp.vy *= 0.94;
        sp.life -= sp.decay * dt;
        if (sp.life <= 0) {
          sparks.splice(j, 1);
          continue;
        }
        ctx.beginPath();
        ctx.arc(sp.x, sp.y, sp.size * sp.life, 0, Math.PI * 2);
        ctx.fillStyle = sp.hot
          ? "rgba(239, 248, 255, " + sp.life.toFixed(3) + ")"
          : "rgba(255, 158, 77, " + sp.life.toFixed(3) + ")";
        ctx.fill();
      }
    }

    function render(now) {
      if (destroyed) return;
      var dt = Math.min(0.05, Math.max(0.001, (now - lastTime) / 1000));
      lastTime = now;

      var moving = false;
      if (!dragging) {
        moving = springStep(dt);
      }

      var tx = xForNorm(pos);
      thumb.style.transform = "translate3d(" + tx.toFixed(2) + "px, -50%, 0)";

      if (ctx) {
        ctx.save();
        ctx.scale(dpr, dpr);
        ctx.clearRect(0, 0, trackW, trackH);

        // Subtle knob glow on canvas
        var glowCx = tx + THUMB_W / 2;
        var glowR = currentIndex === 2 ? 42 : 28;
        var grad = ctx.createRadialGradient(glowCx, trackH / 2, 2, glowCx, trackH / 2, glowR);
        grad.addColorStop(
          0,
          currentIndex === 2 ? "rgba(255, 122, 26, 0.34)" : "rgba(255, 122, 26, 0.16)"
        );
        grad.addColorStop(1, "rgba(255, 122, 26, 0)");
        ctx.fillStyle = grad;
        ctx.fillRect(0, 0, trackW, trackH);

        drawTrail(now / 1000);
        drawEffects(dt);
        ctx.restore();
      }

      var keepAlive =
        moving ||
        dragging ||
        sparks.length > 0 ||
        ripples.length > 0 ||
        (currentIndex === 2 && !prefersReducedMotion());

      if (keepAlive) {
        rafId = requestAnimationFrame(render);
      } else {
        rafId = 0;
      }
    }

    function ensureLoop() {
      if (!rafId && !destroyed) {
        lastTime = performance.now();
        rafId = requestAnimationFrame(render);
      }
    }

    function onPointerDown(e) {
      if (e.button !== 0 && e.pointerType === "mouse") return;
      dragging = true;
      glideActive = false;
      dragStartX = e.clientX;
      dragStartPos = pos;
      trackWrap.classList.add("dragging");
      try {
        trackWrap.setPointerCapture(e.pointerId);
      } catch (_) {}
      var clickedNorm = normForX(e.clientX);
      pos = clickedNorm;
      target = clickedNorm;
      ensureLoop();
    }

    function onPointerMove(e) {
      if (!dragging) return;
      var deltaNorm = (e.clientX - dragStartX) / thumbTravel();
      pos = clamp(normForX(e.clientX), 0, 1);
      if (Math.abs(deltaNorm) < 0.001) {
        pos = clamp(dragStartPos, 0, 1);
      }
      var previewIdx = clamp(Math.round(pos * 2), 0, 2);
      if (previewIdx !== currentIndex) {
        currentIndex = previewIdx;
        updateUI(previewIdx);
      }
      ensureLoop();
    }

    function onPointerUp(e) {
      if (!dragging) return;
      dragging = false;
      trackWrap.classList.remove("dragging");
      try {
        trackWrap.releasePointerCapture(e.pointerId);
      } catch (_) {}
      var snapped = clamp(Math.round(pos * 2), 0, 2);
      var changed = snapped !== currentIndex;
      currentIndex = snapped;
      target = snapped / 2;
      spawnArrivalEffects(snapped);
      updateUI(snapped);
      ensureLoop();
      if (changed && typeof onChange === "function") {
        onChange(LEVELS[snapped].key);
      }
    }

    function onKeyDown(e) {
      var next = currentIndex;
      if (e.key === "ArrowRight" || e.key === "ArrowUp") {
        next = clamp(currentIndex + 1, 0, 2);
      } else if (e.key === "ArrowLeft" || e.key === "ArrowDown") {
        next = clamp(currentIndex - 1, 0, 2);
      } else if (e.key === "Home") {
        next = 0;
      } else if (e.key === "End") {
        next = 2;
      } else {
        return;
      }
      e.preventDefault();
      selectIndex(next, true);
    }

    trackWrap.addEventListener("pointerdown", onPointerDown);
    trackWrap.addEventListener("pointermove", onPointerMove);
    trackWrap.addEventListener("pointerup", onPointerUp);
    trackWrap.addEventListener("pointercancel", onPointerUp);
    trackWrap.addEventListener("keydown", onKeyDown);

    var ro = null;
    if (typeof ResizeObserver !== "undefined") {
      ro = new ResizeObserver(function () {
        measure();
        ensureLoop();
      });
      ro.observe(trackWrap);
    }

    measure();
    updateUI(currentIndex);
    ensureLoop();

    function setLevel(level) {
      var idx = normalizeLevel(level);
      if (idx !== currentIndex) {
        selectIndex(idx, false);
      }
    }

    function destroy() {
      destroyed = true;
      if (rafId) {
        cancelAnimationFrame(rafId);
        rafId = 0;
      }
      if (ro) {
        ro.disconnect();
        ro = null;
      }
      trackWrap.removeEventListener("pointerdown", onPointerDown);
      trackWrap.removeEventListener("pointermove", onPointerMove);
      trackWrap.removeEventListener("pointerup", onPointerUp);
      trackWrap.removeEventListener("pointercancel", onPointerUp);
      trackWrap.removeEventListener("keydown", onKeyDown);
      instances.delete(container);
    }

    instances.set(container, { setLevel: setLevel, destroy: destroy });
  }

  function setLevel(container, level) {
    if (!container) return;
    var inst = instances.get(container);
    if (inst && typeof inst.setLevel === "function") {
      inst.setLevel(level);
    }
  }

  window.__caelumEffortSlider = {
    mount: mount,
    setLevel: setLevel
  };
})();
