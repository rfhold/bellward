const stride = 44;
const HDR = 'rgba16float';
const samples = 4;

export async function graphics(canvas, game, onError) {
  let device;
  try {
    const adapter = await navigator.gpu?.requestAdapter({powerPreference:'high-performance'});
    device = await adapter?.requestDevice();
  } catch (error) {
    console.warn('WebGPU initialization failed; trying WebGL 2.', error);
  }
  if (!device) {
    const {webgl} = await import('./webgl.js');
    const draw = await webgl(canvas, game, onError, stride);
    canvas.dataset.renderer = 'webgl2';
    return draw;
  }
  canvas.dataset.renderer = 'webgpu';
  device.addEventListener('uncapturederror', e => onError(e.error));
  device.lost.then(info => onError(Error(`GPU disconnected. ${info.message}`)));
  const ctx = canvas.getContext('webgpu');
  const format = navigator.gpu.getPreferredCanvasFormat();
  ctx.configure({device,format,alphaMode:'opaque'});
  async function module(file) {
    const source = await fetch(file);
    if (!source.ok) throw Error(`Cannot load ${file}`);
    const code = (await source.text()).replace('@group(3)', '@group(0)');
    const shader = device.createShaderModule({code,label:file});
    const log = await shader.getCompilationInfo();
    const errors = log.messages.filter(m=>m.type==='error');
    if (errors.length) throw Error(errors.map(m=>`${file}:${m.lineNum} ${m.message}`).join('\n'));
    return shader;
  }
  const [ink,bloom] = await Promise.all([module('ink.wgsl'),module('bloom.wgsl')]);
  const uniforms = device.createBuffer({size:448,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST});
  const mesh = transparent => device.createRenderPipelineAsync({
    layout:'auto', label:transparent?'Ink':'Opaque',
    vertex:{module:ink,entryPoint:'vertex',buffers:[{arrayStride:stride,attributes:[
      {shaderLocation:0,offset:0,format:'float32x3'},
      {shaderLocation:1,offset:12,format:'float32x4'},
      {shaderLocation:2,offset:28,format:'float32x4'}
    ]}]},
    fragment:{module:ink,entryPoint:'fragment',targets:[{format:HDR,blend:transparent?{
      color:{srcFactor:'src-alpha',dstFactor:'one-minus-src-alpha'},
      alpha:{srcFactor:'one',dstFactor:'one-minus-src-alpha'}
    }:undefined}]},
    multisample:{count:samples},
    depthStencil:{format:'depth24plus',depthWriteEnabled:!transparent,depthCompare:'greater-equal'}
  });
  const post = (entryPoint,target=HDR)=>device.createRenderPipelineAsync({
    layout:'auto',vertex:{module:bloom,entryPoint:'screen'},
    fragment:{module:bloom,entryPoint,targets:[{format:target}]}
  });
  const [solid,strokes,h,v,mix]=await Promise.all([mesh(false),mesh(true),post('horizontal'),post('vertical'),post('composite',format)]);
  const sampler=device.createSampler({magFilter:'linear',minFilter:'linear'});
  const bind=(pipe,...items)=>device.createBindGroup({layout:pipe.getBindGroupLayout(0),
    entries:items.map((resource,binding)=>({resource,binding}))});
  const batches=[solid,strokes].map(pipe=>({pipe,bind:bind(pipe,{buffer:uniforms})}));
  let w,hgt,color,depth,base,light,blur,passes;
  const textures=[];
  function resize(){
    w=canvas.width;
    hgt=canvas.height;
    for (const t of textures)t.destroy();
    textures.length=0;
    const texture=(format,scale=1,sampleCount=1)=>{
      const t=device.createTexture({size:[Math.ceil(w/scale),Math.ceil(hgt/scale)],format,sampleCount,
        usage:GPUTextureUsage.RENDER_ATTACHMENT|(sampleCount===1?GPUTextureUsage.TEXTURE_BINDING:0)});
      textures.push(t);
      return t.createView();
    };
    color=texture(HDR,1,samples);
    depth=texture('depth24plus',1,samples);
    base=texture(HDR);light=texture(HDR,2);blur=texture(HDR,2);
    passes=[[h,bind(h,sampler,base),light],[v,bind(v,sampler,light),blur],[mix,bind(mix,sampler,base,blur)]];
  }
  return function draw(){
    if (w!==canvas.width||hgt!==canvas.height)resize();
    const command=device.createCommandEncoder();
    const bytes=game.memory.buffer;
    device.queue.writeBuffer(uniforms,0,bytes,game.read(4),448);
    const pass=command.beginRenderPass({colorAttachments:[{view:color,resolveTarget:base,loadOp:'clear',storeOp:'discard',clearValue:[0.1,0.12,0.08,1]}],
      depthStencilAttachment:{view:depth,depthLoadOp:'clear',depthStoreOp:'discard',depthClearValue:0}});
    batches.forEach((batch,i)=>{
      const count=game.read(i*2+1);
      if (!count)return;
      const size=count*stride;
      if (!batch.buffer||batch.buffer.size<size){
        batch.buffer?.destroy();
        batch.buffer=device.createBuffer({size:Math.ceil(size/262144)*262144,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.VERTEX});
      }
      device.queue.writeBuffer(batch.buffer,0,bytes,game.read(i*2),size);
      pass.setPipeline(batch.pipe);pass.setBindGroup(0,batch.bind);
      pass.setVertexBuffer(0,batch.buffer);pass.draw(count);
    });
    pass.end();
    for (const [pipe,group,destination] of passes){
      const view=destination??ctx.getCurrentTexture().createView();
      const fx=command.beginRenderPass({colorAttachments:[{view,loadOp:'clear',storeOp:'store',clearValue:[0,0,0,1]}]});
      fx.setPipeline(pipe);fx.setBindGroup(0,group);fx.draw(3);fx.end();
    }
    device.queue.submit([command.finish()]);
  };
}
