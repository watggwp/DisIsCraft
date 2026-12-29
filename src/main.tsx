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
    <main>
      <header>
        <strong>DisIsCraft</strong>
        {version && <span>v{version}</span>}
      </header>
      <section>
        <ServerPanel log={log} />
        <h2>แชตและเหตุการณ์ล่าสุด</h2>
        <div role="log">{events.map((event, index) => <p key={index}>{event}</p>)}</div>
      </section>
    </main>
  )
}

createRoot(document.getElementById('root')!).render(<App />)
