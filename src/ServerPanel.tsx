import { useState, type FormEvent } from 'react'
import { invoke } from '@tauri-apps/api/core'

type Status = {
  version: { name: string; protocol: number }
  players?: { online?: number; max?: number }
}

export default function ServerPanel({ log }: { log: (message: string) => void }) {
  const [host, setHost] = useState(localStorage.host || 'play.amorycraft.com')
  const [port, setPort] = useState(localStorage.port || '25565')
  const [busy, setBusy] = useState(false)
  const [result, setResult] = useState<{ address: string; status: Status }>()
  const [error, setError] = useState('')

  async function probe(event: FormEvent) {
    event.preventDefault()
    const address = host.trim() + ':' + port
    setBusy(true)
    setError('')
    setResult(undefined)
    try {
      const status = await invoke<Status>('status', { host: host.trim(), port: Number(port) })
      if (!status.version?.name) throw Error('คำตอบไม่มีข้อมูลเวอร์ชัน')
      setResult({ address, status })
      log(address + ' • เซิร์ฟเวอร์ออนไลน์')
    } catch (reason) {
      setError(String(reason))
      log(address + ' • ตรวจสอบไม่สำเร็จ • ' + reason)
    } finally {
      setBusy(false)
    }
  }

  return <>
    <h1>ควบคุมบอท</h1>
    <form onSubmit={probe}>
      <label>เซิร์ฟเวอร์<input required maxLength={255} value={host} onChange={event => {
        setHost(event.target.value); localStorage.host = event.target.value
      }}/></label>
      <label>พอร์ต<input type="number" min="1" max="65535" required value={port} onChange={event => {
        setPort(event.target.value); localStorage.port = event.target.value
      }}/></label>
      <button disabled={busy}>{busy ? 'กำลังตรวจสอบ…' : 'ตรวจเซิร์ฟเวอร์'}</button>
    </form>
    <div aria-live="polite">
      {result && <article className="server"><strong>เซิร์ฟเวอร์ออนไลน์</strong><p>{result.address}</p>
        <dl><dt>เวอร์ชัน</dt><dd>{result.status.version.name}</dd>
        <dt>โปรโตคอล</dt><dd>{result.status.version.protocol}</dd>
        <dt>ผู้เล่น</dt><dd>{result.status.players?.online ?? '—'} / {result.status.players?.max ?? '—'}</dd></dl></article>}
      {error && <p role="alert">{error}</p>}
    </div>
    <h2>บอทยังไม่ได้เข้าเกม</h2>
    <button disabled>เชื่อมต่อ</button> <button disabled>หยุด</button>
    <small>ระบบล็อกอินสำหรับ Minecraft 26.4.1 อยู่ระหว่างพัฒนา</small>
  </>
}
