import React, { useEffect, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { getVersion } from '@tauri-apps/api/app'
import ServerPanel from './ServerPanel'
import './style.css'

function App() {
  const [events, setEvents] = useState<string[]>([])
  const [version, setVersion] = useState('')

  useEffect(() => {
    void getVersion().then(setVersion).catch(() => {})
  }, [])

  function log(message: string) {
    const time = new Date().toLocaleTimeString('th-TH')
    setEvents(previous => [`${time}  ${message}`, ...previous].slice(0, 80))
  }

  return (
    <main className="wrap">
      <header>
        <div className="brand">
          <span className="badge" aria-hidden="true">D</span>
          <div><strong>DisIsCraft</strong><div className="sub">Minecraft Java</div></div>
        </div>
        {version && <span>v{version}</span>}
      </header>
      <section className="panel">
        <ServerPanel log={log} />
      </section>
      <section className="panel">
        <div className="heading">
          <h2>บันทึกการตรวจสอบ</h2>
          {events.length > 0 && <button className="quiet" onClick={() => setEvents([])}>ล้างบันทึก</button>}
        </div>
        {events.length === 0 && <p className="empty">ผลการตรวจสอบเซิร์ฟเวอร์จะแสดงที่นี่</p>}
        <div role="log">{events.map((event, index) => <p key={index}>{event}</p>)}</div>
      </section>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<App />)
