"""Run with Python Playwright + Chromium, against only the local Rust test fixture."""
from pathlib import Path
import os
import subprocess
import sys
import time
import tempfile
from playwright.sync_api import sync_playwright

def parallel_tabs(browser, url, url_file, out):
    # The test-only frame metadata gives label positions, never an action API.
    # All interaction goes through actual pointer and keyboard events.
    tabs = []
    for _ in range(2):
        page = browser.new_page(viewport={"width":1440,"height":920})
        page.add_init_script("""
          const previous = window.fetch;
          window.fetch = async (...args) => {
            const r = await previous(...args);
            if (args[0] === '/frame' && r.status === 200) {
              const data = await r.clone().arrayBuffer();
              const size = new DataView(data).getUint32(0,true);
              window.renderCount = (window.renderCount || 0) + 1;
              window.testTargets = JSON.parse(new TextDecoder().decode(
                new Uint8Array(data,4,size))).targets;
            }
            return r;
          };
        """)
        page.goto(url)
        assert page.evaluate("""async () => {
            const faces=await document.fonts.load('16px "Noto Sans Thai"','หน้าควบคุม');
            return faces.length>0 && faces[0].status==='loaded';
        }""")
        assert "SIL OPEN FONT LICENSE" in page.request.get(url.rstrip("/")+"/OFL.txt").text()
        tabs.append(page)

    def point(tab, label):
        tab.wait_for_function("s=>window.testTargets?.some(t=>t[0]===s)", arg=label,timeout=8000)
        return tab.evaluate("s=>window.testTargets.find(t=>t[0]===s).slice(1)",label)

    def click(tab, label):
        x, y = point(tab, label)
        tab.mouse.click(x,y)

    left, right = tabs
    click(left, "ควบคุม")
    point(left, "ส่งแชต")
    # Opening a bot on one display must leave the other display on Fleet.
    point(right, "ควบคุม")
    assert not right.evaluate("window.testTargets.some(t=>t[0]==='ส่งแชต')")
    click(right,"ควบคุม")
    for tab, draft in zip(tabs,["test-first","test-second"]):
        click(tab, "พิมพ์ข้อความหรือคำสั่ง")
        tab.locator("#input:focus").wait_for(state="attached",timeout=5000)
        tab.keyboard.insert_text(draft)
        point(tab,draft)
    assert not left.evaluate("window.testTargets.some(t=>t[0]==='test-second')")
    assert not right.evaluate("window.testTargets.some(t=>t[0]==='test-first')")
    # The first frame containing the draft still uses the previous hit-test map.
    # Wait for the next rendered frame. Never retry a bot command.
    frames = [tab.evaluate("window.renderCount") for tab in tabs]
    for tab, n in zip(tabs,frames):
        tab.wait_for_function("n=>window.renderCount>n",arg=n,timeout=8000)
    clicks = [point(tab,"ส่งแชต") for tab in tabs]
    for tab, (x,y) in zip(tabs,clicks):
        tab.mouse.click(x,y)
    received = url_file.with_suffix(".received")
    for _ in range(100):
        left.wait_for_timeout(50)
        if received.exists() and len(received.read_text().splitlines()) >= 2:
            break
    assert received.exists(), f"Neither chat arrived from targets {clicks}"
    assert sorted(received.read_text().splitlines()) == ["test-first","test-second"]
    left.locator("#leave").click()
    right.wait_for_timeout(800)
    assert right.locator("canvas").is_visible()
    right.screenshot(path=out / "lan-shared-chat.png")
    for tab in tabs:
        tab.close()
    print("two simultaneous tabs, isolated drafts, two messages on same mock bot OK")

def main(out):
    root = Path(__file__).resolve().parents[1]
    out.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory() as folder:
        url_file = Path(folder) / "url"
        process = subprocess.Popen(
            ["cargo", "test", "--locked", "lan_loopback_preview", "--", "--ignored"],
            cwd=root, env=dict(os.environ, DISISCRAFT_PREVIEW_URL=str(url_file)))
        try:
            for _ in range(1200):
                if url_file.exists() and url_file.stat().st_size:
                    break
                assert process.poll() is None
                time.sleep(.1)
            url = url_file.read_text()
            assert url.startswith("http://127.0.0.1:")
            with sync_playwright() as pw:
                browser = pw.chromium.launch(args=["--enable-unsafe-swiftshader"])
                for width, scale in [(360, 2), (480, 1.5), (810, 1.25), (1440, 1)]:
                    page = browser.new_page(viewport={"width":width,"height":800},
                        device_scale_factor=scale,has_touch=width<810)
                    errors = []
                    page.on("pageerror", lambda e: errors.append(str(e)))
                    page.add_init_script("""
                        const network=window.fetch;
                        window.observed=[];
                        window.fetch=(path,req)=>{
                          if(path==='/frame') window.observed.push(...JSON.parse(req.body).events);
                          return network(path,req);
                        };
                    """)
                    page.goto(url)
                    page.locator("canvas").wait_for(timeout=15000)
                    page.wait_for_function("document.querySelector('canvas').width === Math.round(innerWidth*devicePixelRatio)")
                    page.wait_for_timeout(900)
                    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth && document.querySelector('nav').scrollWidth <= innerWidth")
                    page.screenshot(path=out / f"lan-{width}.png", scale="css")
                    if width < 810:
                        assert page.evaluate("""[...document.querySelectorAll("nav button")].every(
                              b=>b.offsetHeight>=44&&b.offsetWidth>=44)""")
                        page.locator("#tip").tap()
                        page.locator("#actions").wait_for()
                        page.screenshot(path=out/f"touch-{width}.png",scale="css")
                        page.locator("#secondary").tap()
                        page.touchscreen.tap(2,2)
                        page.wait_for_function("()=>window.observed.some(e=>e.button?.[2]===true && !e.button[3])")
                        assert page.locator("#tip").get_attribute("aria-pressed")=="false"
                        for key in ["shift", "drag"]:
                            page.locator("#"+key).tap()
                            assert page.locator("#"+key).get_attribute("aria-pressed") == "true"
                        page.mouse.move(2,5)
                        page.mouse.down()
                        page.mouse.move(2,92,steps=6)
                        page.mouse.up()
                        page.wait_for_function("()=>window.observed.some(e=>e.button?.[3] && (e.button[4]&1))")
                        page.wait_for_function("()=>window.observed.some(e=>e.move?.[1]===92)")
                        page.locator("#tip").tap()
                        page.locator("#reset").tap()
                        for key in ["shift","drag"]:
                            assert page.locator("#"+key).get_attribute("aria-pressed")=="false"
                        page.locator("#keyboard").tap()
                        page.keyboard.insert_text("ทดสอบ")
                        page.wait_for_function("""()=>window.observed.some(e=>e.text==="ทดสอบ")""")
                    page.locator("#leave").click()
                    assert page.locator("#welcome").is_visible()
                    assert not errors,errors
                    page.close()
                    print(width,scale,"OK",flush=True)
                parallel_tabs(browser,url,url_file,out)
                browser.close()
        finally:
            url_file.write_text("stop")
            assert process.wait(timeout=15) == 0

if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
