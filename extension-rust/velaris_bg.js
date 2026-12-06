(function () {
  'use strict';

  let bgEnabled = true;
  let rafId = 0;
  let isInitialized = false;
  let renderFn = null;
  let canvasEl = null;

  function applyBackgroundState(enabled) {
    bgEnabled = Boolean(enabled);
    if (document.body) {
      document.body.classList.toggle('velaris-off', !bgEnabled);
    }
    if (!canvasEl) canvasEl = document.getElementById('velaris-bg');
    if (canvasEl) {
      canvasEl.style.opacity = bgEnabled ? '1' : '0';
    }
    if (bgEnabled && isInitialized && !rafId && renderFn) {
      rafId = requestAnimationFrame(renderFn);
    } else if (!bgEnabled && rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
  }

  window.__setVelarisBgEnabled = function (enabled) {
    applyBackgroundState(enabled);
  };

  function loadInitialPreference() {
    if (typeof chrome !== 'undefined' && chrome.storage && chrome.storage.local) {
      chrome.storage.local.get(['animated_bg'], (res) => {
        if (chrome.runtime && chrome.runtime.lastError) return;
        const enabled = res && typeof res.animated_bg === 'boolean' ? res.animated_bg : true;
        applyBackgroundState(enabled);
      });
    }
  }

  function initVelarisBg() {
    const canvas = document.getElementById('velaris-bg');
    if (!canvas) return;
    canvasEl = canvas;
    loadInitialPreference();
    if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
      applyBackgroundState(false);
      return;
    }

    const gl = canvas.getContext('webgl', {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      powerPreference: 'low-power'
    });
    if (!gl) return;

    const vertSrc = [
      'attribute vec2 position;',
      'varying vec2 vUv;',
      'void main() {',
      '  vUv = position * 0.5 + 0.5;',
      '  gl_Position = vec4(position, 0.0, 1.0);',
      '}'
    ].join('\n');

    const fragSrc = [
      'precision highp float;',
      'varying vec2 vUv;',
      'uniform vec2 u_resolution;',
      'uniform float u_time;',
      'uniform float u_grain;',
      'uniform vec3 u_colors[4];',
      'uniform vec3 u_bg;',
      'vec3 permute(vec3 x) { return mod(((x*34.0)+1.0)*x, 289.0); }',
      'float snoise(vec2 v){',
      '  const vec4 C = vec4(0.211324865405187, 0.366025403784439, -0.577350269189626, 0.024390243902439);',
      '  vec2 i  = floor(v + dot(v, C.yy));',
      '  vec2 x0 = v - i + dot(i, C.xx);',
      '  vec2 i1 = (x0.x > x0.y) ? vec2(1.0, 0.0) : vec2(0.0, 1.0);',
      '  vec4 x12 = x0.xyxy + C.xxzz;',
      '  x12.xy -= i1;',
      '  i = mod(i, 289.0);',
      '  vec3 p = permute(permute(i.y + vec3(0.0, i1.y, 1.0)) + i.x + vec3(0.0, i1.x, 1.0));',
      '  vec3 m = max(0.5 - vec3(dot(x0,x0), dot(x12.xy,x12.xy), dot(x12.zw,x12.zw)), 0.0);',
      '  m = m*m; m = m*m;',
      '  vec3 x = 2.0 * fract(p * C.www) - 1.0;',
      '  vec3 h = abs(x) - 0.5;',
      '  vec3 ox = floor(x + 0.5);',
      '  vec3 a0 = x - ox;',
      '  m *= 1.79284291400159 - 0.85373472095314 * (a0*a0 + h*h);',
      '  vec3 g;',
      '  g.x  = a0.x  * x0.x  + h.x  * x0.y;',
      '  g.yz = a0.yz * x12.xz + h.yz * x12.yw;',
      '  return 130.0 * dot(m, g);',
      '}',
      'void main() {',
      '  vec2 uv = vUv;',
      '  float ratio = u_resolution.x / max(u_resolution.y, 1.0);',
      '  vec2 p = uv - 0.5;',
      '  p.x *= ratio;',
      '  float t = u_time * 0.1;',
      '  float n1 = snoise(p * 0.4 + vec2(t * 0.2, -t * 0.3));',
      '  float n2 = snoise(p * 0.55 + vec2(-t * 0.15, t * 0.25) + n1 * 0.25);',
      '  float n3 = snoise(p * 0.75 + vec2(t * 0.1, -t * 0.2) + n2 * 0.2);',
      '  vec3 col = u_bg;',
      '  float dist = length(p) * 1.5;',
      '  float vignette = 1.0 - smoothstep(0.3, 1.2, dist);',
      '  col = mix(col, u_colors[0], smoothstep(-0.15, 0.55, n1) * 0.55);',
      '  col = mix(col, u_colors[1], smoothstep(0.0, 0.65, n2) * 0.42);',
      '  col = mix(col, u_colors[2], smoothstep(-0.2, 0.50, n3) * 0.36);',
      '  col = mix(col, u_colors[3], smoothstep(-0.15, 0.55, n1 * n2) * 0.62);',
      '  float glow = smoothstep(0.8, 0.0, dist) * 0.14;',
      '  col += u_colors[1] * glow;',
      '  col = mix(col * 0.25, col, vignette);',
      '  float grain = fract(sin(dot(uv, vec2(12.9898, 78.233))) * 43758.5453 + u_time);',
      '  col += (grain - 0.5) * u_grain * 0.06;',
      '  gl_FragColor = vec4(col, 1.0);',
      '}'
    ].join('\n');

    function compile(type, src) {
      const s = gl.createShader(type);
      if (!s) return null;
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
        gl.deleteShader(s);
        return null;
      }
      return s;
    }

    const vs = compile(gl.VERTEX_SHADER, vertSrc);
    const fs = compile(gl.FRAGMENT_SHADER, fragSrc);
    if (!vs || !fs) return;

    const program = gl.createProgram();
    if (!program) return;
    gl.attachShader(program, vs);
    gl.attachShader(program, fs);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return;
    gl.useProgram(program);

    const buffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]),
      gl.STATIC_DRAW
    );

    const pos = gl.getAttribLocation(program, 'position');
    gl.enableVertexAttribArray(pos);
    gl.vertexAttribPointer(pos, 2, gl.FLOAT, false, 0, 0);

    const locs = {
      res: gl.getUniformLocation(program, 'u_resolution'),
      time: gl.getUniformLocation(program, 'u_time'),
      grain: gl.getUniformLocation(program, 'u_grain'),
      colors: gl.getUniformLocation(program, 'u_colors'),
      bg: gl.getUniformLocation(program, 'u_bg')
    };

    const hexToRgb = (hex) => {
      const h = hex.replace('#', '');
      return [
        parseInt(h.slice(0, 2), 16) / 255,
        parseInt(h.slice(2, 4), 16) / 255,
        parseInt(h.slice(4, 6), 16) / 255
      ];
    };

    // Balanced obsidian-dominant palette with clearly visible moving crimson/ember waves
    const bgRgb = hexToRgb('#0D0303');
    const paletteFlat = new Float32Array([
      ...hexToRgb('#4A0920'), // dark crimson mist
      ...hexToRgb('#B84A10'), // warm ember wave
      ...hexToRgb('#7A062E'), // deep ruby accent
      ...hexToRgb('#0D0303')  // obsidian void
    ]);

    const speed = 2.0;
    const grain = 0.25;

    const resize = () => {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      const w = Math.max(1, Math.floor(window.innerWidth * dpr));
      const h = Math.max(1, Math.floor(window.innerHeight * dpr));
      if (canvas.width !== w || canvas.height !== h) {
        canvas.width = w;
        canvas.height = h;
        gl.viewport(0, 0, w, h);
      }
    };

    resize();
    window.addEventListener('resize', resize, { passive: true });

    isInitialized = true;
    const render = (t) => {
      if (!bgEnabled) {
        rafId = 0;
        return;
      }
      if (!document.hidden) {
        gl.uniform2f(locs.res, canvas.width, canvas.height);
        gl.uniform1f(locs.time, t * 0.001 * speed);
        gl.uniform1f(locs.grain, grain);
        gl.uniform3f(locs.bg, bgRgb[0], bgRgb[1], bgRgb[2]);
        gl.uniform3fv(locs.colors, paletteFlat);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
      }
      rafId = requestAnimationFrame(render);
    };
    renderFn = render;

    if (bgEnabled) {
      rafId = requestAnimationFrame(render);
    }

    window.addEventListener('pagehide', () => {
      if (rafId) cancelAnimationFrame(rafId);
      window.removeEventListener('resize', resize);
    }, { once: true });
  }

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initVelarisBg, { once: true });
  } else {
    initVelarisBg();
  }
})();
