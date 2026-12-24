// Naga translates the same scene and bloom entry points used by WebGPU.
export async function webgl(canvas, game, onError, stride) {
  const gl = canvas.getContext('webgl2', {alpha:false, antialias:false, depth:false});
  if (!gl) throw Error('The spell range requires WebGL 2 or WebGPU. The native Bevy range is also available.');
  canvas.addEventListener('webglcontextlost', () => onError(Error('WebGL context lost. Reload the range to reconnect.')));
  const response = await fetch('shaders.json');
  if (!response.ok) throw Error('Cannot load the WebGL shaders. Restart preview.py.');
  const shaders = await response.json();
  function program(vertex, fragment) {
    const pipe = gl.createProgram();
    for (const [name, type] of [[vertex, gl.VERTEX_SHADER], [fragment, gl.FRAGMENT_SHADER]]) {
      const shader = gl.createShader(type);
      gl.shaderSource(shader, shaders[name].source);
      gl.compileShader(shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
        throw Error(`${name}: ${gl.getShaderInfoLog(shader)}`);
      }
      gl.attachShader(pipe, shader);
      gl.deleteShader(shader);
    }
    gl.linkProgram(pipe);
    if (!gl.getProgramParameter(pipe, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(pipe));
    gl.useProgram(pipe);
    for (const [name, unit] of Object.entries(shaders[fragment].textures)) {
      gl.uniform1i(gl.getUniformLocation(pipe, name), unit);
    }
    return pipe;
  }
  const mesh = program('vertex', 'fragment');
  const post = ['horizontal', 'vertical', 'composite'].map(name => program('screen', name));
  const scene = gl.createBuffer();
  gl.bindBufferBase(gl.UNIFORM_BUFFER, 0, scene);
  for (let i = 0; i < gl.getProgramParameter(mesh, gl.ACTIVE_UNIFORM_BLOCKS); ++i) {
    gl.uniformBlockBinding(mesh, i, 0);
  }
  const geometry = gl.createVertexArray();
  const vertices = gl.createBuffer();
  gl.bindVertexArray(geometry);
  gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
  for (const [index, size, offset] of [[0,3,0], [1,4,12], [2,4,28]]) {
    gl.enableVertexAttribArray(index);
    gl.vertexAttribPointer(index, size, gl.FLOAT, false, stride, offset);
  }
  gl.bindVertexArray(null);
  gl.clearDepth(0);
  gl.depthFunc(gl.GEQUAL);
  gl.clearColor(0.1, 0.12, 0.08, 1);
  gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

  const format = gl.getExtension('EXT_color_buffer_float') || gl.getExtension('EXT_color_buffer_half_float')
    ? gl.RGBA16F : gl.RGBA8;
  const counts = type => gl.getInternalformatParameter(gl.RENDERBUFFER, type, gl.SAMPLES) ?? [];
  const colorCounts = counts(format);
  const depthCounts = counts(gl.DEPTH_COMPONENT24);
  const samples = [4,2].find(n => colorCounts.includes(n) && depthCounts.includes(n)) ?? 0;
  const cleanup = [];
  function target(width, height, depth=false, multisample=false) {
    const fbo = gl.createFramebuffer();
    cleanup.push(() => gl.deleteFramebuffer(fbo));
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    function attach(type, point) {
      const buffer = gl.createRenderbuffer();
      cleanup.push(() => gl.deleteRenderbuffer(buffer));
      gl.bindRenderbuffer(gl.RENDERBUFFER, buffer);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, multisample ? samples : 0, type, width, height);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, point, gl.RENDERBUFFER, buffer);
    }
    let texture;
    if (multisample) {
      attach(format, gl.COLOR_ATTACHMENT0);
    } else {
      texture = gl.createTexture();
      cleanup.push(() => gl.deleteTexture(texture));
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.texStorage2D(gl.TEXTURE_2D, 1, format, width, height);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    }
    if (depth) attach(gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT);
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE) {
      throw Error('WebGL could not allocate the spell range render targets.');
    }
    return {width, height, texture, fbo};
  }
  let stage, base, light, blur, screen;
  function resize(width, height) {
    for (const dispose of cleanup.splice(0)) dispose();
    screen = {width, height, fbo:null};
    base = target(width, height, !samples);
    stage = samples ? target(width, height, true, true) : base;
    light = target(Math.ceil(width/2), Math.ceil(height/2));
    blur = target(light.width, light.height);
  }
  function bind(dst) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, dst.fbo);
    gl.viewport(0, 0, dst.width, dst.height);
  }
  function filter(pipe, dst, ...inputs) {
    bind(dst);
    gl.useProgram(pipe);
    inputs.forEach((input, i) => {
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, input.texture);
    });
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  return function draw() {
    const {width, height} = canvas;
    if (width !== stage?.width || height !== stage.height) resize(width, height);
    bind(stage);
    gl.useProgram(mesh);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const bytes = game.memory.buffer;
    gl.bufferData(gl.UNIFORM_BUFFER, new Uint8Array(bytes, game.read(4), 448), gl.DYNAMIC_DRAW);
    gl.bindVertexArray(geometry);
    for (let i = 0; i < 2; i++) {
      const count = game.read(i*2+1);
      if (!count) continue;
      if (i) {
        gl.enable(gl.BLEND);
        gl.depthMask(false);
      }
      gl.bufferData(gl.ARRAY_BUFFER, new Uint8Array(bytes, game.read(i*2), count*stride), gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, count);
    }
    gl.bindVertexArray(null);
    gl.disable(gl.BLEND);
    gl.disable(gl.DEPTH_TEST);
    if (samples) {
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, base.fbo);
      gl.blitFramebuffer(0,0,width,height, 0,0,width,height, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    }
    filter(post[0], light, base);
    filter(post[1], blur, light);
    filter(post[2], screen, base, blur);
  };
}
