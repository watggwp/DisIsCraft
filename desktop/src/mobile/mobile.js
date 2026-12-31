"use strict";
const $ = id => document.getElementById(id);
const canvas = document.querySelector("canvas");
const dialog = document.querySelector("dialog");
const touchSheet=$("actions");
const input = $("input");
$("address").textContent = location.host;

// Draw the same clipped, premultiplied sRGBA meshes that the host paints.
// The host sends patches to the font atlas and caches icons per display.
function renderer() {
  const gl = canvas.getContext("webgl2", {alpha:false, antialias:false, depth:false});
  if (!gl) throw Error("เบราว์เซอร์นี้ไม่รองรับ WebGL 2 กรุณาเปิดการเร่งกราฟิกหรือเปลี่ยนเบราว์เซอร์");
  const program = gl.createProgram();
  function shader(type, source) {
    const part = gl.createShader(type);
    gl.shaderSource(part, "#version 300 es\n" + source);
    gl.compileShader(part);
    if (!gl.getShaderParameter(part,gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(part));
    gl.attachShader(program,part);
    gl.deleteShader(part);
  }
  shader(gl.VERTEX_SHADER, `
    layout(location=0) in vec2 pos;
    layout(location=1) in vec2 uv;
    layout(location=2) in vec4 color;
    out vec2 texcoord;
    out vec4 tint;
    uniform vec2 size;
    void main() {
      gl_Position=vec4((pos/size*2.0-1.0)*vec2(1.0,-1.0),0.0,1.0);
      texcoord=uv;
      tint=color;
    }`);
  shader(gl.FRAGMENT_SHADER, `
    precision highp float;
    uniform sampler2D atlas;
    in vec2 texcoord;
    in vec4 tint;
    out vec4 pixel;
    void main() { pixel=tint*texture(atlas,texcoord); }`);
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program,gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
  gl.useProgram(program);
  const size = gl.getUniformLocation(program,"size");
  const textures = new Map();
  const vertices = gl.createBuffer(), indices = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER,vertices);
  gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,indices);
  for (let i=0;i<3;i++) gl.enableVertexAttribArray(i);
  gl.vertexAttribPointer(0,2,gl.FLOAT,false,20,0);
  gl.vertexAttribPointer(1,2,gl.FLOAT,false,20,8);
  gl.vertexAttribPointer(2,4,gl.UNSIGNED_BYTE,true,20,16);
  gl.enable(gl.BLEND);
  gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
  function release(id) {
    if (textures.has(id)) gl.deleteTexture(textures.get(id));
    textures.delete(id);
  }
  function draw(data,{width,height,scale}) {
    const length=new DataView(data).getUint32(0,true);
    const meta=JSON.parse(new TextDecoder().decode(new Uint8Array(data,4,length)));
    let offset=4+length;
    const take=n=>{const chunk=new Uint8Array(data,offset,n); offset+=n; return chunk};
    const w=Math.round(width*scale), h=Math.round(height*scale);
    if(canvas.width!==w || canvas.height!==h){canvas.width=w;canvas.height=h}
    gl.viewport(0,0,w,h);
    gl.disable(gl.SCISSOR_TEST);
    gl.clear(gl.COLOR_BUFFER_BIT);
    gl.uniform2f(size,width,height);
    const target=gl.TEXTURE_2D;
    for(const [id,tw,th,x,y,nearest] of meta.textures){
      const pixels=take(tw*th*4);
      if(!textures.has(id)) textures.set(id,gl.createTexture());
      gl.bindTexture(target,textures.get(id));
      if(x<0) {
        const filter=nearest?gl.NEAREST:gl.LINEAR;
        gl.texParameteri(target,gl.TEXTURE_MIN_FILTER,filter);
        gl.texParameteri(target,gl.TEXTURE_MAG_FILTER,filter);
        gl.texParameteri(target,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
        gl.texParameteri(target,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
        gl.texImage2D(target,0,gl.RGBA,tw,th,0,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
      } else gl.texSubImage2D(target,0,x,y,tw,th,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
    }
    gl.enable(gl.SCISSOR_TEST);
    for(const [id,x,y,r,b,n,m] of meta.meshes) {
      const left=Math.round(x*scale),bottom=Math.round(b*scale);
      gl.scissor(left,h-bottom,Math.max(0,Math.round(r*scale)-left),Math.max(0,bottom-Math.round(y*scale)));
      gl.bindTexture(target,textures.get(id));
      gl.bufferData(gl.ARRAY_BUFFER,take(n*20),gl.STREAM_DRAW);
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,take(m*4),gl.STREAM_DRAW);
      gl.drawElements(gl.TRIANGLES,m,gl.UNSIGNED_INT,0);
    }
    meta.free.forEach(release);
    return meta;
  }
  return {draw,clear(){textures.forEach((_,id)=>release(id))}};
}

let painter, ticket="", epoch=0, seq=0, connected=false, busy=false, timer;
let events=[], upload, lastEvent=0, mods=0, objectURL;
let pointer=null, shift=false, drag=false, secondary=false;
function viewport(){
  return {
    width:Math.min(4096,Math.max(360,canvas.clientWidth||innerWidth)),
    height:Math.min(3072,Math.max(320,canvas.clientHeight||innerHeight-40)),
    scale:Math.min(2,Math.max(1,devicePixelRatio))
  };
}
function post(path, body, token=ticket, large=false) {
  const headers={"Content-Type":"application/json"};
  if(token) headers.Authorization="Bearer "+token;
  if(large) headers["X-Lan-Import"]="1";
  const signal=AbortSignal.timeout?.(large?30000:15000);
  return fetch(path,{method:"POST",headers,body,signal,keepalive:path==="/disconnect",cache:"no-store",redirect:"error"});
}
function stop(reason) {
  const old=ticket;
  ++epoch;
  ticket="";
  clearTimeout(timer);
  connected=busy=false;
  events=[];
  upload=undefined;
  pointer=null;
  shift=drag=false;
  setSecondary(false);
  touchSheet.close();
  $("shift").setAttribute("aria-pressed","false");
  $("drag").setAttribute("aria-pressed","false");
  mods=0;
  input.blur();
  input.value="";
  dialog.close();
  $("file").value=$("copy").value="";
  painter?.clear();
  $("app").hidden=true;
  $("welcome").hidden=false;
  $("join").hidden=false;
  $("status").textContent=reason;
  if(old) post("/disconnect","",old).catch(()=>{});
}
function leave(){stop("ตัดการเชื่อมต่อแท็บนี้แล้ว")}
async function connect(){
  if(ticket)return;
  const run=++epoch;
  $("join").hidden=true;
  $("status").textContent="กำลังเปิดแดชบอร์ดผ่าน LAN…";
  try {
    painter??=renderer();
    const response=await post("/connect","");
    if(!response.ok && run!==epoch)return;
    if(!response.ok) return stop(response.status===429?
      "จำนวนการเชื่อมต่อเต็มแล้ว ปิดแท็บที่ไม่ใช้งานแล้วลองใหม่":
      "เชื่อมต่อไม่ได้ โปรดใช้ที่อยู่ LAN ที่แสดงในแอป");
    const newTicket=await response.text();
    if(run!==epoch){post("/disconnect","",newTicket).catch(()=>{});return}
    ticket=newTicket;
    seq=0;
    schedule(0);
  }catch(e){if(run===epoch)stop(e.message)}
}
$("join").onclick=connect;
$("leave").onclick=leave;
window.addEventListener("pagehide",leave);
window.addEventListener("pageshow",e=>{if(e.persisted)connect()});
canvas.addEventListener("webglcontextlost",e=>{e.preventDefault();painter=null;stop("การแสดงผลหยุดลง กรุณาเชื่อมต่อใหม่")});
function schedule(ms){
  clearTimeout(timer);
  if(ticket&&!busy) timer=setTimeout(poll,ms);
}
async function poll(){
  if(busy||!ticket)return;
  const run=epoch;
  busy=true;
  let delay=500;
  try {
    // Split pointer transitions so that even a short tap holds the button
    // for one egui frame. Never retry commands after a failed HTTP response.
    const boundary=events.findIndex(e=>e.button);
    const list=events.splice(0,boundary<0?64:Math.min(64,boundary+1));
    const request={...viewport(),events:list,mods,seq:seq+1,upload};
    upload=undefined;
    const response=await post("/frame",JSON.stringify(request),ticket,request.upload!==undefined);
    if(run!==epoch)return;
    // 429 is emitted only before admission. Retain input in order, including
    // pointer-up, and never replay an accepted or ambiguous request.
    if(response.status===429) {
      events.unshift(...list);
      if(events.length>500) return stop("คิวเต็ม กรุณาเชื่อมต่อใหม่");
      if(request.upload!==undefined)upload=request.upload;
      delay=100;
      return;
    }
    if(!response.ok)return stop(response.status===401?"สิ้นสุดการเชื่อมต่อแท็บนี้แล้ว":"ขาดการเชื่อมต่อ กรุณาลองอีกครั้ง");
    const packet=await response.arrayBuffer();
    if(run!==epoch)return;
    seq++;
    if(!connected) {
      connected=true;
      $("status").textContent="เชื่อมต่อแล้ว";
      $("welcome").hidden=true;
      $("app").hidden=false;
      lastEvent=performance.now();
    }
    const meta=painter.draw(packet,request);
    canvas.style.cursor=meta.cursor;
    if(!meta.editing && document.activeElement===input) input.blur();
    if(meta.editing && !matchMedia("(pointer:coarse)").matches && !dialog.open && !touchSheet.open) input.focus({preventScroll:true});
    actions(meta);
    delay=document.hidden?3000:performance.now()-lastEvent<450?32:550;
  }catch(e){
    if(run===epoch) stop("การเชื่อมต่อหยุดลง · "+e.message);
  }finally{
    if(run===epoch){
      busy=false;
      schedule(delay===100?delay:events.length||upload!==undefined?0:delay);
    }
  }
}
function queue(event) {
  if(!connected||dialog.open)return;
  if(event.move&&events.at(-1)?.move)events.pop();
  if(events.length>500)return stop("การเชื่อมต่อช้าเกินไป กรุณาเชื่อมต่อใหม่");
  events.push(event);
  lastEvent=performance.now();
  schedule(0);
}

function show(message){
  $("message").textContent=message;
  if(!dialog.open)dialog.showModal();
}
function actions({link,copy,file}){
  if(copy){
    $("copy").hidden=false;
    $("copy").value=copy;
    show("คัดลอกข้อความที่เลือก");
    $("copy").select();
  }
  if(file==="Import"){
    $("file").hidden=false;
    dialog.appendChild($("file"));
    show("เลือกไฟล์สำรองโปรไฟล์ JSON ขนาดไม่เกิน 5 MiB");
  }
  if(link?.startsWith("https://github.com/watggwp/DisIsCraft/") || file?.Export){
    const a=$("link");
    a.hidden=false;
    if(file?.Export){
      objectURL=URL.createObjectURL(new Blob([file.Export],{type:"application/json"}));
      a.href=objectURL;
      a.download="DisIsCraft-profiles.json";
      a.textContent="ดาวน์โหลด";
      show("ไฟล์สำรองพร้อมแล้ว จัดเก็บในที่ปลอดภัย");
    }else{
      a.href=link;
      a.removeAttribute("download");
      a.textContent="เปิด GitHub";
      show("เปิดหน้ารุ่นและอัปเดตในแท็บใหม่");
    }
  }
}
$("file").onchange=async e=>{
  const file=e.target.files[0],run=epoch;
  if(!file)return;
  if(file.size>5242880)return show("ไฟล์ใหญ่เกิน 5 MiB");
  try{
    const text=await file.text();
    if(run!==epoch)return;
    upload=text;
    dialog.close();
    schedule(0);
  }catch{show("อ่านไฟล์ไม่ได้ ลองอีกครั้ง")}
};
$("close").onclick=()=>dialog.close();
dialog.onclose=()=>{
  if(objectURL)URL.revokeObjectURL(objectURL);
  objectURL=undefined;
  $("link").hidden=$("copy").hidden=$("file").hidden=true;
  $("copy").value=$("file").value="";
};
function setSecondary(enabled){
  secondary=enabled;
  $("tip").textContent=enabled?"ขวา":"คำสั่ง";
  $("tip").setAttribute("aria-pressed",String(enabled));
}
$("tip").onclick=()=>{
  if(pointer)cancelPointer();
  touchSheet.showModal();
};
$("secondary").onclick=()=>{
  setSecondary(true);
  touchSheet.close();
};
$("reset").onclick=()=>{
  if(shift)$("shift").click();
  if(drag)$("drag").click();
  setSecondary(false);
  touchSheet.close();
};
$("dismiss").onclick=()=>touchSheet.close();

// Touch uses scroll by default. Explicit dragging avoids moving an item
// when the user is simply swiping through a long inventory.
function flags(e) {
  return ((e.shiftKey||shift)?1:0) | ((e.ctrlKey||e.metaKey)?2:0) | (e.altKey?4:0);
}
function coords(e) {
  const rect=canvas.getBoundingClientRect(), size=viewport();
  return [Math.round((e.clientX-rect.left)*size.width/rect.width),Math.round((e.clientY-rect.top)*size.height/rect.height)];
}
$("shift").onclick=()=>{
  shift=!shift;
  $("shift").setAttribute("aria-pressed",String(shift));
  mods=shift?1:0;
};
$("drag").onclick=()=>{
  drag=!drag;
  $("drag").setAttribute("aria-pressed",String(drag));
};
canvas.oncontextmenu=e=>e.preventDefault();
canvas.onpointerdown=e=>{
  if(!e.isPrimary || pointer || ![0,2].includes(e.button))return;
  e.preventDefault();
  canvas.setPointerCapture(e.pointerId);
  mods=flags(e);
  const xy=coords(e);
  const down=e.pointerType!=="touch"||drag;
  pointer={xy,start:performance.now(),down,right:secondary||e.button===2,scroll:false};
  queue({move:xy});
  if(down)queue({button:[...xy,pointer.right,true,mods]});
};
canvas.onpointermove=e=>{
  if(!e.isPrimary)return;
  mods=flags(e);
  const xy=coords(e);
  if(pointer&&!pointer.down) {
    const delta=xy[1]-pointer.xy[1];
    if(!pointer.scroll&&Math.abs(delta)<6)return;
    pointer.scroll=true;
    pointer.xy=xy;
    queue({wheel:[0,delta,0]});
  }else queue({move:xy});
};
canvas.onpointerup=e=>{
  if(!pointer||!e.isPrimary)return;
  const xy=coords(e);
  if(!pointer.scroll) {
    if(secondary)setSecondary(false);
    const right=pointer.right||(!pointer.down&&performance.now()-pointer.start>460);
    queue({move:xy});
    if(!pointer.down)queue({button:[...xy,right,true,mods]});
    queue({button:[...xy,right,false,mods]});
  }
  pointer=null;
};
function cancelPointer(){
  if(pointer?.down)queue({button:[-1,-1,pointer.right,false,0]});
  pointer=null;
  queue("leave");
}
canvas.onpointercancel=cancelPointer;
canvas.onpointerleave=()=>{if(!pointer)queue("leave")};
canvas.addEventListener("wheel",e=>{
  e.preventDefault();
  const factor=e.deltaMode===1?20:e.deltaMode===2?canvas.clientHeight:1;
  const delta=x=>Math.round(Math.max(-4000,Math.min(4000,-x*factor)));
  queue({move:coords(e)});
  queue({wheel:[delta(e.deltaX),delta(e.deltaY),flags(e)]});
},{passive:false});

$("keyboard").onpointerdown=e=>e.preventDefault();
$("keyboard").onclick=()=>{
  if(document.activeElement===input)input.blur();
  else input.focus({preventScroll:true});
};
const keys=["Backspace","Delete","Enter","Escape","Tab","Home","End","PageUp","PageDown","ArrowLeft","ArrowRight","ArrowUp","ArrowDown"];
function key(e,down) {
  if(!connected||dialog.open||touchSheet.open||e.isComposing||e.target.closest?.("button"))return;
  mods=flags(e);
  const command=e.ctrlKey||e.metaKey;
  if(command&&["v","c","x"].includes(e.key.toLowerCase()))return;
  if(keys.includes(e.key)||(command&&["a","y","z"].includes(e.key.toLowerCase()))){
    e.preventDefault();
    queue({key:[e.key,down,mods]});
  }else if(down&&!command&&!e.altKey&&e.key.length===1&&document.activeElement!==input){
    e.preventDefault();
    queue({text:e.key});
  }
}
window.addEventListener("keydown",e=>key(e,true));
window.addEventListener("keyup",e=>key(e,false));
input.oninput=e=>{
  if(e.isComposing)return;
  if(input.value)queue({text:input.value.slice(0,8000)});
  input.value="";
};
input.oncompositionend=()=>{
  if(input.value)queue({text:input.value.slice(0,8000)});
  input.value="";
};
input.onbeforeinput=e=>{
  const command={deleteContentBackward:"Backspace",deleteContentForward:"Delete",insertLineBreak:"Enter",insertParagraph:"Enter"}[e.inputType];
  if(command){
    e.preventDefault();
    queue({key:[command,true,mods]});
    queue({key:[command,false,mods]});
  }
};
for(const action of ["copy","cut","paste"]) window.addEventListener(action,e=>{
  if(!connected||dialog.open)return;
  e.preventDefault();
  queue(action==="paste"?{paste:e.clipboardData.getData("text/plain").slice(0,8000)}:action);
});
function resize(){
  const v=window.visualViewport;
  $("app").style.height=(v?.height??innerHeight)+"px";
  schedule(0);
}
window.visualViewport?.addEventListener("resize",resize);
window.addEventListener("resize",resize);
window.addEventListener("blur",()=>{mods=0;cancelPointer()});
document.addEventListener("visibilitychange",()=>schedule(0));
resize();
connect();
