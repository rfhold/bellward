import {graphics} from './gpu.js';
const $=selector=>document.querySelector(selector);
const canvas=$('canvas');
const colors=['#ff7bde','#ff9550','#64ceff','#ffdb70','#73e3a0','#ebddbb','#9adaff'];
const spells=[
  ['Arcane beam',0,'Hold','A piercing line of light. Angle a forward shield to redirect it.','M2 19 18 5l-2 5L6 20z M17 2l1 3 4 1-4 1-1 4-1-4-4-1 4-1z M3 15l6-5'],
  ['Arcane orb',0,'Hold','Rapid pulses of arcane light. Each bolt travels on its own.','M4 17 15 6a3 3 0 0 1 4 4L8 20l2-5z M3 12l5-4 M13 19l5-5'],
  ['Arcane nova',0,'Pulse','Arcane energy tears outward, throwing nearby targets back.','M12 2v6m0 8v6M2 12h6m8 0h6M3 3l6 6m6 6 6 6M3 21l6-6m6-6 6-6'],
  ['Fire stream',1,'Hold','Aim near a target to catch it. Sweep away to send fresh fire in a new direction.','M14 2C15 9 5 8 7 14c-2-1-2-2-2-3-5 14 18 14 14 0-1 2-2 3-3 3 3-4 1-9-2-12ZM11 21q-5-3 2-9-1 4 2 5 0 3-2 4'],
  ['Quick fireball',1,'Tap','A small, fast ember with a sharp impact.','M3 13 12 5Q22 1 20 11L10 21l3-6-10 5 6-9z M14 11q-2-3 2-4 4 1 1 4z'],
  ['Large fireball',1,'Charge','Hold to charge in place. Release to burst at your aim point. Direct hits deal the most damage.','M4 15q-3-6 7-11l-1 3Q19 0 22 4q-3 1-3 5 3 15-16 12l6-3q-5 1-7-2z M10 14a4 4 0 1 1 4 2l-7 2z'],
  ['Lightning strike',2,'Tap','Call a bolt down onto the ground or any point on a dome.','M15 1 7 11h5l-3 7L19 7h-6z M3 21l7-3 4 5 M10 18l9-2 M6 17l-3-3'],
  ['Lightning burst',2,'Pulse','Discharge in all directions, hitting nearby targets once.','M3 10l3-6 4 1 3-3 6 3-1 3 4 4-3 6-4-1-4 5-7-3 2-4-4-2z M14 6l-6 7h4l-2 5 6-8h-4z'],
  ['Lightning chain',2,'Hold','Swing your aim to strike a fresh path. Frost extends each jump.','M1 15l6-5 1 4 6-8 1 6 8-4 M4 6l3-2 M17 18l4-3 M9 20l4-4'],
  ['Forward shield',3,'Hold','Plant your feet to raise a curved shelter. Release to move or turn.','M3 18Q5 4 16 3Q23 8 20 16Q13 21 3 18z M16 3Q13 10 20 16'],
  ['Shield wall',3,'Tap','Place a translucent barrier across the path of a spell.','M3 4 21 9v12L3 16z M3 4l7 8-7 4 M21 9l-6 5 6 7'],
  ['Dome shield',3,'Tap','Shelter everybody nearby under a stationary golden dome.','M2 16a10 11 0 0 1 20 0 M2 16a10 3 0 1 0 20 0 10 3 0 1 0-20 0 M8 11l4-5'],
  ['Heal radius',4,'Pulse','A bank of green mist restores everyone it reaches.','M12 2v12 M6 8h12 M5 12c-14 9 28 9 14 0 M6 21h12'],
  ['Heal beam',4,'Tap','A short link restores health and clears heat and frost.','M2 19 14 7M6 21 17 10 M17 2v8 M13 6h8 M4 12l3-3'],
  ['Revive',4,'Pulse','A rising wave brings fallen companions back to their feet.','M12 21V4 M8 8l4-5 4 5 M12 20Q1 19 2 10q8 1 10 10ZM12 17Q22 16 22 8q-9 1-10 9Z'],
  ['Wind push',5,'Tap','A rolling gust pushes targets and feeds an open flame.','M2 10h11c7 0 3-10-2-5 M4 14h15c5 0 4-6 1-6 M4 17h8c5 0 3 6-1 4'],
  ['Wind burst',5,'Pulse','A low wave sweeps leaves and targets away from the caster.','M6 6C17-2 28 10 16 13Q5 16 10 8 M21 16C12 26-4 17 5 9 M5 20l3-3'],
  ['Ice stream',6,'Tap','Cold vapor slows movement and coats the ground with frost.','M1 18q16-2 16-15l3 5M3 13 10 6v5 M9 20l11-7 M17 18l4 3 M21 18l-4 3'],
  ['Cold flash',6,'Pulse','An expanding ripple chills nearby targets. Follow with lightning.','M12 2v20 M3 7l18 10 M3 17 21 7 M9 4l3 3 3-3 M9 20l3-3 3 3 M4 11l4-1-1-4 M17 18l-1-4 4-1'],
];
const clashes=[
  ['Beam deflection',3,'Beam + Shield','The incoming beam reflects off the rival’s shield at the angle of incidence.',9],
  ['Steam cloud',6,'Fire + Ice','The streams stop at their intersection and release a plume of steam.',17],
  ['Fanned flame',1,'Fire + Wind','A crosswind widens the jet and boosts its heat.',3],
  ['Frost conductor',2,'Ice + Lightning','Chilled targets extend the chain’s reach and send arcs through the frost.',8],
  ['Bolt rebound',0,'Orb + Shield','A shield changes the direction and ownership of each incoming bolt.',1],
  ['Dome impact',3,'Fireball + Dome','The dome intercepts a heavy fireball before it reaches the caster.',11],
  ['Nova guard',3,'Nova + Shield','The shield cuts a wedge out of the blast. Watch the exposed mannequin get knocked back.',9],
  ['Beam on wall',3,'Beam + Wall','The wall absorbs the beam. Gold ripples spread from the point of contact.',10],
  ['Orb on wall',3,'Orb + Wall','Each bolt breaks against the wall and scatters gold embers.',10],
  ['Nova on wall',3,'Nova + Wall','The wall stops the wave across its width. The flanks stay exposed.',10],
  ['Beam on dome',3,'Beam + Dome','The dome takes the beam while both mannequins shelter inside.',11],
  ['Orb on dome',3,'Orb + Dome','Watch each bolt lose its energy against the curved shell.',11],
  ['Nova on dome',3,'Nova + Dome','The blast splits around the dome and throws the exposed mannequin back.',11],
  ['Strike on dome',2,'Strike + Dome','Three strikes land at different points on the roof. Both characters inside stay protected.',6],
  ['Strike on guard',2,'Strike + Shield','The guard catches the bolt above its caster.',9],
  ['Fire on guard',1,'Fire + Shield','The jet divides and curls around the front of the guard.',3],
  ['Fire on wall',1,'Fire + Wall','Follow the contact point as the caster sweeps the wall.',3],
  ['Fire on dome',1,'Fire + Dome','Flames climb the outside of the dome and cool as they rise.',3],
  ['Direct and splash',1,'Impact','The red target takes the full hit. The blue target catches the edge of the blast.',5],
  ['Sprint dodge',1,'Evasion','Same shot, earlier move. Red sprints clear while the fireball bursts at the original aim point.',5],
];
const icons={
  help:'M12 21a9 9 0 1 0 0-18 9 9 0 1 0 0 18 M9 9a3 3 0 1 1 4 3q-1 0-1 2 M12 17h.1',
  left:'M3 7v5h5 M3 12a9 9 0 1 1 3 7',right:'M21 7v5h-5 M21 12a9 9 0 1 0-3 7',
  home:'M3 9V4h5 M16 4h5v5 M3 15v5h5 M16 20h5v-5 M12 9l3 3-3 3-3-3z',
  expand:'M4 10V4h6 M14 4h6v6 M4 14v6h6 M14 20h6v-6',
  restore:'M4 10h6V4 M14 4v6h6 M4 14h6v6 M14 20v-6h6',
  prev:'M15 6l-6 6 6 6',next:'M9 6l6 6-6 6',
  play:'M8 5l11 7-11 7z',pause:'M8 6h2v12H8z M15 6h2v12h-2z',
  step:'M5 6l9 6-9 6z M18 6v12',restart:'M18 7a8 8 0 1 1-11 0l5-3 M12 9V4H6',
  close:'M6 6l12 12 M6 18 18 6'
};
const svg=(d,size=19,fill='none')=>`<svg viewBox="0 0 24 24" width="${size}" height="${size}" aria-hidden="true" stroke="currentColor" stroke-linejoin="round" stroke-linecap="round" stroke-width="1.65" fill="${fill}"><path d="${d}"/></svg>`;
for(const [key,path] of Object.entries(icons)){
  const node=$('#'+key);
  if (node) node.innerHTML=svg(path);
}
const fail=error=>{
  $('#notice').hidden=false;
  $('#notice').textContent=error.message;
  document.body.dataset.status='error';
  console.error(error);
};
async function start(){
  const {instance}=await WebAssembly.instantiateStreaming(fetch('range.wasm'));
  const game=instance.exports;
  const draw=await graphics(canvas,game,fail);
  let spell=0,duel=0,mode='study',playing=false,zoom=1,yaw=0,dirty=true;
  let mx=0,my=0,drag=null,held=null,last=0,lastDraw=0;
  const keys=new Set();
  const LIVE=spells.length+clashes.length;
  const timeline=$('#time');
  const rival=$('#rival');
  const duration=game.read(8);
  const decoder=new TextDecoder();
  const data=()=>mode==='clash'?clashes:spells;
  const index=()=>mode==='clash'?duel:spell;
  const live=()=>mode==='live';
  const choose=()=>live()?LIVE:mode==='clash'?19+duel:spell;
  const slug=name=>name.toLowerCase().replaceAll(' ','-');
  const invalidate=()=>{dirty=true};
  function release(){
    keys.clear();
    held=null;drag=null;
    game.cancel();
  }
  function toggle(play){
    playing=play;
    $('#play').setAttribute('aria-label',playing?'Pause':'Play');
    $('#play').innerHTML=svg(playing?icons.pause:icons.play,18,'currentColor');
    if (!play)release();
    invalidate();
  }
  $('#help').onclick=()=>{toggle(false);$('dialog').showModal()};
  function pick(i,reset=true){
    release();
    if(mode==='clash')duel=i;else spell=i;
    if(reset){
      game.select(choose());
      toggle(live());
      $('#peak').style.left=`${game.read(9)/duration*100}%`;
    }
    const [name,family,kind,text]=data()[i];
    history.replaceState(null,'',`#${live()?'cast/':''}${slug(name)}`);
    $('#title').textContent=name;
    $('#description').textContent=text;
    $('#kind').textContent=kind;
    $('#emblem').innerHTML=svg(spells[mode==='clash'?clashes[i][4]:i][4],32);
    document.documentElement.style.setProperty('--accent',colors[family]);
    for(const [j,node] of Array.from($('#list').children).entries())node.setAttribute('aria-pressed',i===j);
    $('#list').children[i].scrollIntoView({block:'nearest',inline:'nearest'});
    invalidate();
  }
  function switchMode(next){
    mode=next;
    document.body.classList.toggle('live',live());
    for(const button of document.querySelectorAll('nav button'))button.setAttribute('aria-pressed',button.dataset.mode===mode);
    for(const id of ['scrub','clock','end','browse'])$('#'+id).hidden=live();
    for(const id of ['keys','opposition','health'])$('#'+id).hidden=!live();
    $('#category').textContent=mode==='clash'?'Encounters':live()?'Choose a spell':'Spellbook';
    $('#total').textContent=data().length;
    $('#list').replaceChildren(...data().map(([name,family,kind,,path],i)=>{
      const button=document.createElement('button');
      button.className='spell'+(i&&family!==data()[i-1][1]&&mode!=='clash'?' group':'');
      button.style.setProperty('--accent',colors[family]);
      button.innerHTML=svg(mode==='clash'?spells[path][4]:path,23)+name+(['Hold','Charge'].includes(kind)?`<small>${kind.toUpperCase()}</small>`:'');
      button.onclick=()=>pick(i,!live());
      return button;
    }));
    pick(index());
  }
  rival.add(new Option('Idle',0));
  rival.add(new Option('Sprint drill',spells.length+1));
  spells.forEach(([name],i)=>rival.add(new Option(name,i+1)));
  rival.onchange=()=>{invalidate();canvas.focus({preventScroll:true})};
  $('#speed').onchange=()=>canvas.focus({preventScroll:true});
  for(const button of document.querySelectorAll('nav button'))button.onclick=()=>switchMode(button.dataset.mode);
  const cycle=delta=>pick((index()+data().length+delta)%data().length,!live());
  $('#prev').onclick=()=>cycle(-1);
  $('#next').onclick=()=>cycle(1);
  $('#play').onclick=()=>toggle(!playing);
  $('#restart').onclick=()=>{release();game.select(choose());game.seek(0);toggle(true)};
  $('#step').onclick=()=>{toggle(false);game.advance()};
  timeline.max=duration;
  timeline.oninput=()=>{toggle(false);game.seek(+timeline.value)};
  $('#peak').onclick=()=>{toggle(false);game.seek(game.read(9))};
  $('#left').onclick=()=>{yaw-=Math.PI/6;invalidate()};
  $('#right').onclick=()=>{yaw+=Math.PI/6;invalidate()};
  $('#home').onclick=()=>{yaw=0;zoom=1;invalidate()};
  $('#expand').onclick=()=>{
    const wide=document.body.classList.toggle('expanded');
    $('#expand').innerHTML=svg(wide?icons.restore:icons.expand);
    $('#expand').setAttribute('aria-label',wide?'Restore view':'Expand view');
    invalidate();
  };
  function aim(e){
    const r=canvas.getBoundingClientRect();
    mx=(e.clientX-r.left)/r.width*2-1;
    my=(e.clientY-r.top)/r.height*2-1;
  }
  canvas.oncontextmenu=e=>e.preventDefault();
  canvas.onpointerdown=e=>{
    canvas.focus();aim(e);
    canvas.setPointerCapture(e.pointerId);
    if (!live()||e.button===2){drag={id:e.pointerId,x:e.clientX,yaw};return}
    if(e.button===0){held=e.pointerId;game.fire(1);toggle(true)}
  };
  canvas.onpointermove=e=>{
    if(e.pointerType==='mouse'&&live()&&drag?.id===e.pointerId&&(e.buttons&1)&&held===null){
      held=e.pointerId;game.fire(1);toggle(true);
    }
    if(e.pointerType==='mouse'&&held===e.pointerId&&!(e.buttons&1)){
      held=null;game.fire(0);
    }
    if(e.pointerType==='mouse'&&drag?.id===e.pointerId&&live()&&!(e.buttons&2))drag=null;
    if (drag?.id===e.pointerId){yaw=drag.yaw+(e.clientX-drag.x)*0.009;invalidate()}
    else aim(e);
  };
  canvas.onpointerup=canvas.onpointercancel=canvas.onlostpointercapture=e=>{
    if(e.pointerId===held){held=null;if(e.type==='pointerup')game.fire(0);else game.cancel()}
    if(e.pointerId===drag?.id)drag=null;
  };
  canvas.addEventListener('wheel',e=>{
    e.preventDefault();zoom=Math.max(.75,Math.min(1.55,zoom*Math.exp(-e.deltaY*.001)));invalidate();
  },{passive:false});
  window.onblur=()=>toggle(false);
  document.onvisibilitychange=()=>{if(document.hidden)toggle(false)};
  window.onkeydown=e=>{
    if($('dialog').open||e.target.tagName==='SELECT'||e.altKey||e.ctrlKey||e.metaKey)return;
    const k=e.code;
    if(k==='Space'){e.preventDefault();if(!e.repeat)toggle(!playing)}
    if(k==='ArrowRight'||k==='ArrowLeft'){
      if(e.target===timeline)return;
      e.preventDefault();cycle(k==='ArrowRight'?1:-1);
    }
    if(k==='KeyR')$('#home').click();
    if(k==='KeyF'||(k==='Escape'&&document.body.classList.contains('expanded')))$('#expand').click();
    if(k==='Period')$('#step').click();
    keys.add(k);
  };
  window.onkeyup=e=>keys.delete(e.code);
  const axis=(a,b)=>Number(keys.has('Key'+a))-Number(keys.has('Key'+b));
  new ResizeObserver(invalidate).observe(canvas);
  function loop(now){
    if(document.body.dataset.status==='error')return;
    const dt=last?Math.min(.1,(now-last)/1000):0;
    const rotation=axis('E','Q');
    if ((dirty||playing||rotation)&&!document.hidden&&(dirty||now-lastDraw>=1000/65)){
      lastDraw=last=now;
      yaw+=rotation*dt*1.86;
      const {width,height}=canvas.getBoundingClientRect();
      const density=Math.min(devicePixelRatio*1.24,2048/width,1536/height);
      const w=Math.max(1,Math.round(width*density)),h=Math.max(1,Math.round(height*density));
      if(canvas.width!==w||canvas.height!==h){canvas.width=w;canvas.height=h}
      game.render(dt,w/h,yaw,zoom,playing?+$('#speed').value:0,spell,+rival.value,mx,my,axis('D','A'),axis('S','W'),keys.has('ShiftLeft')||keys.has('ShiftRight'));
      try {
        draw();
      } catch (error) {
        fail(error);
        return;
      }
      dirty=false;
      const tick=game.read(5);
      timeline.value=tick;
      timeline.style.setProperty('--pct',100*tick/duration+'%');
      $('#clock').textContent=(tick/60).toFixed(2);
      const info=decoder.decode(new Uint8Array(game.memory.buffer,game.read(6),game.read(7)));
      $('#result').hidden=!info||mode==='study';
      $('#result').textContent=info;
      const charge=game.read(15);
      $('#charge').hidden=!charge||!live();
      $('#charge').textContent=charge===100?'Ready · Release':`Charging  ${charge}%`;
      $('#charge').style.setProperty('--filled',charge+'%');
      const drill=mode==='clash'&&duel>=18;
      $('#health').hidden=!(drill||live());
      if(drill){
        $('#health').firstElementChild.textContent=`Red  ${game.read(11)}`;
        $('#health').lastElementChild.textContent=`Blue  ${game.read(12)}`;
      }else if(live()){
        $('#health').firstElementChild.textContent=`You  ${game.read(10)}`;
        $('#health').lastElementChild.textContent=`Rival  ${game.read(11)}`;
        $('#kind').textContent=game.read(16)>105?'Sprint':spells[spell][2];
      }
      if(!document.body.dataset.status){
        $('#notice').hidden=true;document.body.dataset.status='ready';
      }
    }else if(!rotation&&!playing)last=now;
    requestAnimationFrame(loop);
  }
  function openLink(){
    const hash=location.hash.slice(1);
    const name=hash.replace(/^cast\//,'').replace(/^lightning-string$/,'lightning-chain');
    const find=([title])=>slug(title)===name;
    const clash=clashes.findIndex(find);
    if(clash>=0){
      duel=clash;
      switchMode('clash');
    }else{
      spell=Math.max(0,spells.findIndex(find));
      switchMode(hash.startsWith('cast/')?'live':'study');
      if(live())toggle(false);
    }
  }
  window.onhashchange=openLink;
  openLink();
  requestAnimationFrame(loop);
}
start().catch(fail);
