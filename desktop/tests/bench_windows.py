"""Real egui window, test-only profiles and a localhost-only protocol 774 replay.

Run on interactive Windows x64 with Python and psutil. No external game address.
The fixture uses the same frames as legacy.rs's TCP test. No compression.
"""
import argparse
import ctypes as ct
import json
import math
import os
from pathlib import Path
import socket
import struct
import subprocess
import sys
import time
import psutil

root = Path(__file__).resolve().parents[1]
user = ct.windll.user32
user.FindWindowW.restype = ct.c_void_p
SAMPLES = 100
PERIOD = 0.1
MIB = 1024**2


def read(sock, size):
    reply = bytearray()
    while len(reply) < size:
        data = sock.recv(size - len(reply))
        if not data:
            raise EOFError("local test client disconnected")
        reply.extend(data)
    return bytes(reply)


def frame(sock):
    n = read(sock, 1)[0]
    assert 0 < n < 128  # all fixture frames have one-byte lengths
    return read(sock, n)


def packet(payload):
    assert len(payload) < 128
    return bytes([len(payload)]) + payload


def join(listener):
    sock, peer = listener.accept()
    assert peer[0] == "127.0.0.1"
    sock.settimeout(4)
    sock.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    assert frame(sock)[0] == 0
    hello = frame(sock)
    assert hello[0] == 0 and hello[2:].startswith(b"Bench")
    name = hello[1:2+hello[1]]
    sock.sendall(packet(b"\x02" + hello[-16:] + name + b"\x00"))
    assert frame(sock) == b"\x03"
    assert frame(sock)[0] == 0
    sock.sendall(packet(b"\x0e\x00"))
    assert frame(sock) == b"\x07\x00"
    sock.sendall(packet(b"\x03"))
    assert frame(sock) == b"\x03"
    sock.sendall(packet(b"\x30"))
    return sock


def cpu(proc):
    t = proc.cpu_times()
    return t.user + t.system


def sample(proc, clients, minimized):
    # Send a system chat and keepalive per client every 100 ms, then validate replies.
    text = b"loopback dashboard sample"
    chat = packet(b"\x77\x08" + struct.pack(">H",len(text)) + text + b"\x00")
    latency, traffic = [], 0
    rss = [proc.memory_info().rss]
    begin_cpu, begin = cpu(proc), time.perf_counter()
    for tick in range(SAMPLES):
        token = struct.pack(">q", tick)
        data = chat + packet(b"\x2b" + token)
        sent = []
        for sock in clients:
            sent.append(time.perf_counter())
            sock.sendall(data)
        for sock, start in zip(clients, sent):
            reply = frame(sock)
            assert reply == b"\x1b" + token
            latency.append((time.perf_counter()-start)*1000)
            traffic += len(data) + len(reply) + 1
        rss.append(proc.memory_info().rss)
        time.sleep(max(0, begin+(tick+1)*PERIOD-time.perf_counter()))
    elapsed = time.perf_counter()-begin
    usage = 100*(cpu(proc)-begin_cpu)/elapsed/psutil.cpu_count()
    latency.sort()
    p95 = latency[math.ceil(0.95*len(latency))-1] if latency else None
    result = dict(bots=len(clients),minimized=minimized,seconds=round(elapsed,3),
                  cpu_pct=round(usage,3),rss_mib=round(rss[-1]/MIB,2),
                  peak_mib=round(max(rss)/MIB,2),growth_mib=round((rss[-1]-rss[0])/MIB,2),
                  rtt_p95_ms=round(p95,3) if p95 is not None else None,
                  replies=len(latency),tcp_payload_bytes=traffic)
    print(json.dumps(result),flush=True)
    return result


def cohort(exe, count):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1",0))
        listener.listen(12)
        listener.settimeout(15)
        env = dict(os.environ,DISISCRAFT_BENCH_PORT=str(listener.getsockname()[1]),
                   DISISCRAFT_BENCH_BOTS=str(count))
        child = subprocess.Popen([exe,"--exact","layout_tests::windows_benchmark","--ignored"],
                                 cwd=root,env=env,creationflags=subprocess.CREATE_NO_WINDOW)
        clients, window = [], None
        try:
            proc = psutil.Process(child.pid)
            deadline = time.monotonic()+15
            while time.monotonic()<deadline and child.poll() is None:
                hwnd = user.FindWindowW(None, "DisIsCraft benchmark "+str(child.pid))
                if hwnd:
                    pid = ct.c_ulong()
                    user.GetWindowThreadProcessId(ct.c_void_p(hwnd),ct.byref(pid))
                    assert pid.value==child.pid
                    window = ct.c_void_p(hwnd)
                    break
                time.sleep(.1)
            assert window, "expected a real benchmark window"
            for _ in range(count):
                clients.append(join(listener))
            for minimized in (False, True):
                if minimized:
                    user.ShowWindowAsync(window,6)
                time.sleep(2)
                assert user.IsWindowVisible(window) and bool(user.IsIconic(window))==minimized
                row=sample(proc,clients,minimized)
                assert bool(user.IsIconic(window))==minimized
                yield row
        finally:
            if child.poll() is None:
                if window:
                    user.PostMessageW(window,0x10,0,0)
                try:
                    child.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    child.terminate()
                    child.wait()
                    raise
            for sock in clients:
                sock.close()
            assert child.returncode==0


if __name__=="__main__":
    assert sys.platform=="win32" and ct.sizeof(ct.c_void_p)==8
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", action="store_true", help="Use optimized Windows test binary")
    args = parser.parse_args()
    command = ["cargo", "test", "--locked", "--no-run", "--message-format=json"]
    if args.release:
        command.append("--release")
    build = subprocess.check_output(command, cwd=root)
    binaries = [m["executable"] for m in map(json.loads,build.splitlines())
                if m.get("executable") and m["target"]["name"]=="disiscraft-native"]
    assert len(binaries)==1, binaries
    rows=[]
    out=root/"target"/("benchmark-release.json" if args.release else "benchmark.json")
    for count in (0,1,5,10):
        for result in cohort(binaries[0],count):
            rows.append(result)
            out.write_text(json.dumps(rows,indent=2),encoding="utf8")
    assert len(rows)==8
