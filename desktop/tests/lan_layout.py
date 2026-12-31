"""Run with Python Playwright + Chromium, against only the local Rust test fixture."""
from pathlib import Path
import os
import subprocess
import sys
import time
import tempfile
from playwright.sync_api import sync_playwright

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
                    page.goto(url)
                    page.locator("canvas").wait_for(timeout=15000)
                    page.wait_for_function("document.querySelector('canvas').width === Math.round(innerWidth*devicePixelRatio)")
                    page.wait_for_timeout(900)
                    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth && document.querySelector('nav').scrollWidth <= innerWidth")
                    page.screenshot(path=out / f"lan-{width}.png", scale="css")
                    if width < 810:
                        for key in ["shift", "drag"]:
                            page.locator("#"+key).tap()
                            assert page.locator("#"+key).get_attribute("aria-pressed") == "true"
                            page.locator("#"+key).tap()
                        page.locator("#keyboard").tap()
                        page.keyboard.insert_text("ทดสอบ")
                    page.locator("#leave").click()
                    assert page.locator("#welcome").is_visible()
                    assert not errors,errors
                    page.close()
                    print(width,scale,"OK",flush=True)
                browser.close()
        finally:
            url_file.write_text("stop")
            assert process.wait(timeout=15) == 0

if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
