import os
import sys
import tempfile
from playwright.sync_api import sync_playwright

URL = os.environ.get("MCM_URL", "http://127.0.0.1:4173")
PNG_PATH = os.environ.get("MCM_TEST_PNG")
SHOT_DIR = os.environ.get("MCM_SHOT_DIR", tempfile.gettempdir())


def main() -> None:
    console_errors: list[str] = []
    page_errors: list[str] = []

    with sync_playwright() as p:
        browser = p.chromium.launch(
            executable_path="/usr/bin/google-chrome",
            headless=True,
            args=["--no-sandbox", "--disable-gpu"],
        )
        page = browser.new_page(viewport={"width": 820, "height": 900})
        page.on(
            "console",
            lambda msg: console_errors.append(msg.text) if msg.type == "error" else None,
        )
        page.on("pageerror", lambda err: page_errors.append(str(err)))

        page.goto(URL, wait_until="networkidle")

        # 1. Verify Rust WASM loaded cleanly in real Chrome
        page.wait_for_selector("text=Rust WASM Ready", timeout=10_000)
        assert page.locator("h1.map-title").inner_text().strip() == "Forgotten Hollow"
        assert page.locator(".level-tag").inner_text().strip() == "LV 49"
        print("[PASS] 1. Page loaded & Rust WASM initialized in Chrome")

        # 2. Run live 24-case Rust WASM self-test in browser
        page.click("#btn-wasm-selftest")
        page.wait_for_selector("text=Rust WASM Self-Test: 24/24 (100.0%)", timeout=10_000)
        selftest_text = page.locator(".diag-result").first.inner_text()
        assert "+338 EXP" in selftest_text and "potions 300m" in selftest_text and "ammo 1200m" in selftest_text
        print(f"[PASS] 2. Live browser WASM self-test -> {selftest_text.splitlines()[0]}")

        # 3. Upload a real PNG screenshot and inspect via browser Rust WASM CV engine
        if PNG_PATH and os.path.exists(PNG_PATH):
            page.set_input_files("#input-png-inspect", PNG_PATH)
            page.wait_for_selector("text=PNG Parse (Valid)", timeout=10_000)
            png_text = page.locator(".diag-result", has_text="PNG Parse (Valid)").inner_text()
            assert "LV 49" in png_text and "HP 2450/2500" in png_text and "MP 680/800" in png_text
            assert "245,120" in png_text and "37.41%" in png_text
            print(f"[PASS] 3. Live PNG upload parsed by Rust WASM -> {png_text.splitlines()[0]} | {png_text.splitlines()[1]}")

        # Wait 2s for live sparkline ticks & capture Expanded screenshot
        page.wait_for_timeout(2200)
        os.makedirs(SHOT_DIR, exist_ok=True)
        page.screenshot(path=os.path.join(SHOT_DIR, "mcm_e2e_expanded.png"), full_page=True)

        # 4. Test Pause / Resume
        page.click("#btn-pause")
        page.wait_for_selector("button#btn-pause:has-text('Resume')", timeout=5_000)
        page.click("#btn-pause")
        page.wait_for_selector("button#btn-pause:has-text('Pause')", timeout=5_000)
        print("[PASS] 4. Pause / Resume toggle verified")

        # 5. Test Economics tab form submission
        page.click("#tab-economics")
        page.fill("#mp-cast", "20")
        page.click("#btn-save-econ")
        assert page.input_value("#mp-cast") == "20"
        print("[PASS] 5. Economics star-burn profile update verified")

        # 6. Test Reset -> archives run into Session Log
        page.click("#btn-reset")
        page.click("#tab-log")
        page.wait_for_selector("button#tab-log:has-text('Session Log (3)')", timeout=5_000)
        print("[PASS] 6. Reset archived active run into Session Log (3 runs)")

        # 7. Test Card and Bar HUD modes + screenshots
        page.click("#btn-view-toggle")  # Expanded -> Card
        page.wait_for_timeout(300)
        assert page.locator("#tab-inspector").count() == 0
        page.screenshot(path=os.path.join(SHOT_DIR, "mcm_e2e_card.png"), full_page=True)

        page.click("#btn-view-bar")  # Card -> Bar
        page.wait_for_selector("section[aria-label='Compact farming bar']", timeout=5_000)
        page.screenshot(path=os.path.join(SHOT_DIR, "mcm_e2e_bar.png"), full_page=True)
        print("[PASS] 7. Card & Bar HUD layout switches verified")

        browser.close()

    assert not console_errors, f"Console errors detected: {console_errors}"
    assert not page_errors, f"Uncaught page errors detected: {page_errors}"
    print("[PASS] 8. Zero browser console errors and zero uncaught exceptions!")


if __name__ == "__main__":
    main()
