import React,{useEffect,useState} from 'react'
import {createRoot} from 'react-dom/client'
import ServerPanel from './ServerPanel'
import {getVersion} from '@tauri-apps/api/app'
import {check,type Update} from '@tauri-apps/plugin-updater'
import {relaunch} from '@tauri-apps/plugin-process'
import './style.css'
function App(){
 const [settings,page]=useState(false)
 const [events,E]=useState<string[]>([]),[version,V]=useState(''),[update,U]=useState<Update|null>(null),[message,M]=useState(''),[working,W]=useState(false)
 function log(s:string){E(v=>[new Date().toLocaleTimeString('th-TH')+'  '+s,...v].slice(0,80))}
 async function refresh(){W(true);M('กำลังตรวจสอบ…');try{const u=await check({timeout:12000});U(u);M(u?'พบรุ่นใหม่':'ใช้รุ่นล่าสุดแล้ว');if(u)page(true)}catch(e){M('ตรวจอัปเดตไม่ได้ · '+e)}finally{W(false)}}
 useEffect(()=>{getVersion().then(V);void refresh()},[])
 async function install(){if(!update)return;W(true);let total=0,received=0;try{await update.downloadAndInstall(e=>{if(e.event==='Started')total=e.data.contentLength||0;if(e.event==='Progress'){received+=e.data.chunkLength;M('ดาวน์โหลดแล้ว '+received.toLocaleString()+' ไบต์'+(total?' / '+total.toLocaleString():''))}});await relaunch()}catch(e){M('อัปเดตไม่สำเร็จ · '+e)}finally{W(false)}}
 return <main><header><strong>DisIsCraft</strong><nav><button onClick={()=>page(false)}>ควบคุมบอท</button><button onClick={()=>page(true)}>ตั้งค่า</button></nav></header>{settings?<section><h1>อัปเดตโปรแกรม</h1><p>รุ่นที่ติดตั้ง {version}</p><button disabled={working} onClick={refresh}>ตรวจสอบอัปเดต</button><p role="status">{message}</p>{update&&<article><h2>รุ่นใหม่ {update.version}</h2><pre>{update.body}</pre><button disabled={working} onClick={install}>อัปเดตตอนนี้</button><button disabled={working} onClick={()=>{void update.close();U(null);M('เลื่อนการอัปเดตแล้ว');page(false)}}>ไว้ภายหลัง</button></article>}</section>:<section><ServerPanel log={log}/><h2>แชตและเหตุการณ์ล่าสุด</h2><div role="log">{events.map((s,i)=><p key={i}>{s}</p>)}</div></section>}</main>
}
createRoot(document.getElementById('root')!).render(<App/>)
