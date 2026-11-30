import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { Sparkline } from "./components/Sparkline";

afterEach(() => {
  cleanup();
});

describe("Sparkline component", () => {
  it("renders empty placeholder with fewer than 2 samples", () => {
    render(
      <Sparkline samples={[{ elapsed_secs: 0, exp_per_hr: 100000, net_mesos_per_hr: 5000 }]} />
    );
    expect(screen.getByText(/Collecting rate samples/i)).toBeInTheDocument();
  });

  it("renders SVG polyline when 2+ samples are provided", () => {
    const { container } = render(
      <Sparkline
        samples={[
          { elapsed_secs: 0, exp_per_hr: 200000, net_mesos_per_hr: 10000 },
          { elapsed_secs: 5, exp_per_hr: 260000, net_mesos_per_hr: 12000 },
          { elapsed_secs: 10, exp_per_hr: 310000, net_mesos_per_hr: 15000 },
        ]}
      />
    );
    expect(container.querySelector("svg polyline")).toBeInTheDocument();
  });
});

describe("Maple Classic Meter HUD App", () => {
  it("hides technical status pills unless Dev Mode is ON and orders window sizes Biggest -> Smallest", async () => {
    const { container } = render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });
    expect(screen.getByText("LV 49")).toBeInTheDocument();
    expect(container.querySelector(".theme-classic")).toBeInTheDocument();

    // Technical component status pills are hidden in normal mode
    expect(screen.queryByLabelText("Component health pills")).not.toBeInTheDocument();
    expect(screen.queryByText(/Frame Inspector/i)).not.toBeInTheDocument();

    // Mode buttons ordered strictly Biggest -> Smallest: Full, Card, Bar, Mini
    const modeBtns = ["Full", "Card", "Bar", "Mini"].map((label) =>
      screen.getByRole("button", { name: label })
    );
    for (let i = 0; i < modeBtns.length - 1; i++) {
      expect(
        modeBtns[i].compareDocumentPosition(modeBtns[i + 1]) & Node.DOCUMENT_POSITION_FOLLOWING
      ).toBeTruthy();
    }

    // Switch Full -> Card -> Bar -> Mini -> Full
    fireEvent.click(screen.getByRole("button", { name: "Card" }));
    expect(screen.queryByLabelText("RuneLite plugin switcher")).not.toBeInTheDocument();
    expect(screen.getByText("Times Hit")).toBeInTheDocument();
    expect(screen.getByText(/HP Lost/i)).toBeInTheDocument();
    expect(screen.getByText(/Buff \/ Potion Expiring/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Bar" }));
    expect(screen.getByLabelText("Compact farming bar")).toBeInTheDocument();
    expect(screen.getByText("Pots/hr")).toBeInTheDocument();
    expect(screen.getByText("Hits")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Save Run" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Reset" })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Mini" }));
    expect(screen.getByLabelText("Mini corner pill")).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "+" }));
    expect(screen.getByLabelText("RuneLite plugin switcher")).toBeInTheDocument();
  });

  it("shows Component Status Pills, Target Window, and dual ROI crops when Dev Mode is enabled", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Dev" }));
    expect(screen.getByLabelText("Component health pills")).toBeInTheDocument();
    expect(screen.getByText(/HUD: Glyph/i)).toBeInTheDocument();
    expect(screen.getByText(/Party: 1p Auto/i)).toBeInTheDocument();
    expect(screen.getByText(/Frame Inspector/i)).toBeInTheDocument();
    expect(screen.getByText(/Bottom Status Mask/i)).toBeInTheDocument();
    expect(screen.getByText(/Minimap Title Crop/)).toBeInTheDocument();

    // Turn Dev Mode back off -> pills & Frame Inspector disappear cleanly
    fireEvent.click(screen.getByRole("button", { name: "Dev" }));
    expect(screen.queryByLabelText("Component health pills")).not.toBeInTheDocument();
    expect(screen.queryByText(/Frame Inspector/i)).not.toBeInTheDocument();
  });

  it("provides dedicated Potions & Mana window defaulting to MeowDB Meat (80m) & Lemon (150m)", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    // Separate HP Cost and Mana Cost columns in main ledger + Potions & Mana window open by default
    expect(screen.getByText("HP Cost")).toBeInTheDocument();
    expect(screen.getByText("Mana Cost")).toBeInTheDocument();
    expect(screen.getByText(/0\.50 meso \/ HP/i)).toBeInTheDocument();
    expect(screen.getByText(/1\.00 meso \/ MP/i)).toBeInTheDocument();

    const hpSelect = screen.getByLabelText("MeowDB Classic HP Preset") as HTMLSelectElement;
    const mpSelect = screen.getByLabelText("MeowDB Classic Mana Preset") as HTMLSelectElement;
    expect(hpSelect.value).toBe("Meat");
    expect(mpSelect.value).toBe("Lemon");

    // Switch HP potion to White Potion (+500 HP / 350m = 0.70m/HP)
    fireEvent.change(hpSelect, { target: { value: "White Potion" } });
    fireEvent.click(screen.getByRole("button", { name: /Apply Potions & Mana/i }));
    await waitFor(() => {
      expect(hpSelect.value).toBe("White Potion");
    });
  });

  it("focuses Class Skills on 1st-2nd job passives, Claw Mastery + Basic Throws, and Cleric-only Heal", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    // Plugin 1 (Grind & Econ) shows numbered step-by-step tutorial
    expect(screen.getByRole("region", { name: /Grind and economy tutorial/i })).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Class Skills" }));
    expect(screen.getByLabelText("Class branch selector")).toBeInTheDocument();

    // Redundant Attack Skill / MP-per-cast inputs are gone (implicit in MP potion burn)
    expect(screen.queryByLabelText(/MP per Cast/i)).not.toBeInTheDocument();
    expect(screen.queryByLabelText(/Primary Attack Skill/i)).not.toBeInTheDocument();

    // Assassin: Critical Recovery (0.2), Claw Mastery Star Refund (25%), Basic Throws, & Star presets
    const critInput = screen.getByLabelText(/Crit Chance/i) as HTMLInputElement;
    expect(critInput.value).toBe("0.2");
    const clawMasteryInput = screen.getByLabelText(/Claw Mastery Star Refund %/i) as HTMLInputElement;
    expect(clawMasteryInput.value).toBe("25");
    fireEvent.click(screen.getByRole("button", { name: /20\/m \(Weave\)/i }));
    const basicInput = screen.getByLabelText(/Basic Attack Throws \/ Min/i) as HTMLInputElement;
    expect(basicInput.value).toBe("20");
    fireEvent.click(screen.getByRole("button", { name: /Custom \(33m\)/i }));
    const starInput = screen.getByLabelText(/Mesos \/ Lucky Seven/i) as HTMLInputElement;
    expect(starInput.value).toBe("33");
    expect(screen.getByText(/24\.75m/i)).toBeInTheDocument();

    // Bandit: Nimble / Agile Recovery ONLY — zero throwing star or Claw Mastery inputs!
    fireEvent.click(screen.getByRole("button", { name: "Bandit" }));
    expect(screen.getByLabelText(/Nimble \/ Agile Recovery/i)).toBeInTheDocument();
    expect(screen.queryByLabelText(/Mesos \/ Lucky Seven/i)).not.toBeInTheDocument();
    expect(screen.queryByLabelText(/Claw Mastery Star Refund %/i)).not.toBeInTheDocument();

    // Warrior: Improved HP Item Bonus % defaults to Max Lv 15 (50%)
    fireEvent.click(screen.getByRole("button", { name: "Warrior" }));
    const impHp = screen.getByLabelText(/Improved HP Item Bonus %/i) as HTMLInputElement;
    expect(impHp.value).toBe("50");

    // Bowman: Soul Arrow toggle
    fireEvent.click(screen.getByRole("button", { name: "Bowman" }));
    const soulArrow = screen.getByLabelText(/Soul Arrow Active/i) as HTMLInputElement;
    expect(soulArrow.checked).toBe(true);

    // Mage: Cleric has Cleric Heal, whereas Wizard (I/L) & Wizard (F/P) do NOT have Cleric Heal!
    fireEvent.click(screen.getByRole("button", { name: "Mage" }));
    const impMp = screen.getByLabelText(/Improved MP Item Bonus %/i) as HTMLInputElement;
    expect(impMp.value).toBe("25");
    expect(screen.getByLabelText(/Cleric Heal/i)).toBeInTheDocument();

    fireEvent.click(screen.getByRole("button", { name: "Wizard (I/L)" }));
    expect(screen.queryByLabelText(/Cleric Heal/i)).not.toBeInTheDocument();
    expect(screen.getByLabelText(/Magic Guard/i)).toBeInTheDocument();

    const mpEater = screen.getByLabelText(/MP Eater Max Restore/i) as HTMLInputElement;
    expect(mpEater.value).toBe("0");
    fireEvent.change(mpEater, { target: { value: "180" } });
    expect(mpEater.value).toBe("180");
    fireEvent.change(mpEater, { target: { value: "0" } });
    expect(mpEater.value).toBe("0");

    // Drain tucked under Other / Niche Skills at 0
    const drainInput = screen.getByLabelText(/Drain \/ Life-Steal/i) as HTMLInputElement;
    expect(drainInput.value).toBe("0");
  });

  it("provides numbered step-by-step tutorials in all 3 plugins and unifies Map Buddy + Safe Sell", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    // Top plugin rail is 3 clean tabs (Grind & Econ | Map Buddy | Timers & Hit%)
    const rail = screen.getByLabelText("RuneLite plugin switcher");
    expect(within(rail).queryByRole("button", { name: /^Safe Sell$/i })).not.toBeInTheDocument();

    // Open Plugin 2 (Map Buddy): numbered tutorial + Accuracy/Damage Hits-to-Kill spot check + BFS routes
    fireEvent.click(screen.getByRole("button", { name: /Map Buddy/i }));
    await waitFor(() => {
      expect(screen.getAllByText(/Subway Line 1 <Area 3>/i).length).toBeGreaterThanOrEqual(1);
    });
    expect(screen.getByRole("region", { name: /Quest OCR sync tutorial/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/Your Accuracy \(Checks Hit %\)/i)).toBeInTheDocument();
    expect(screen.getByText(/~4 hit kill/i)).toBeInTheDocument();
    expect(screen.getByText(/Route: Forgotten Hollow → Kerning City/i)).toBeInTheDocument();

    const autoWBtn = screen.getByRole("button", { name: /Auto W: OFF/i });
    fireEvent.click(autoWBtn);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /Auto W: ON/i })).toBeInTheDocument();
    });

    // Safe Sell sub-tab inside Map Buddy: Jr. Wraith's Tablecloth requires 150 (100 Balloon + 50 Flying Pill)
    fireEvent.click(screen.getByRole("button", { name: /^Safe Sell/i }));
    const searchInput = screen.getByPlaceholderText(/Search monsters, maps, quests, or ETC drops/i);
    fireEvent.change(searchInput, { target: { value: "Jr. Wraith" } });
    expect(screen.getByText("KEEP 150")).toBeInTheDocument();

    // Jump straight from Safe Sell to Quests OCR Sync Tutorial via 1-click shortcut
    fireEvent.click(screen.getByRole("button", { name: /Clear/i }));
    fireEvent.click(screen.getByRole("button", { name: /Open Quest OCR Sync/i }));
    expect(screen.getByRole("region", { name: /Quest OCR sync tutorial/i })).toBeInTheDocument();

    // Scan Active / Available (Q) -> marks quests IN PROGRESS
    fireEvent.click(screen.getByRole("button", { name: /Scan Active \/ Available/i }));
    await waitFor(() => {
      expect(screen.getAllByText("IN PROGRESS").length).toBeGreaterThanOrEqual(2);
    });

    // Scan Completed Tab (Q) -> marks Icarus Balloon + Flying Pill DONE and unlocks Tablecloth as SAFE TO SELL!
    fireEvent.click(screen.getByRole("button", { name: /Scan Completed Tab/i }));
    await waitFor(() => {
      expect(screen.getAllByText("DONE").length).toBeGreaterThanOrEqual(3);
    });

    fireEvent.click(screen.getByRole("button", { name: /^Safe Sell/i }));
    fireEvent.change(searchInput, { target: { value: "Jr. Wraith" } });
    await waitFor(() => {
      const badges = screen
        .getAllByText("SAFE TO SELL")
        .filter((el) => el.classList.contains("sell-badge"));
      expect(badges.length).toBe(1);
    });

    // Open Plugin 3 (Timers & Hit%): numbered tutorial + Haste infobox timer + 100% Hit Accuracy calculator
    fireEvent.click(screen.getByRole("button", { name: /Timers & Hit%/i }));
    expect(screen.getByRole("region", { name: /Timers and accuracy tutorial/i })).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: /Haste/i }));
    expect(screen.getByText(/3m 20s/i)).toBeInTheDocument();
    expect(screen.getByText(/100% Hit-Rate Accuracy Calculator/i)).toBeInTheDocument();
  });

  it("saves runs explicitly via Save Run, pauses/resumes, resets into Session Log, and saves Session settings", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Save Run" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /Session Log \(3\)/i })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Resume" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /Session Log \(4\)/i })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Session" }));
    const mapOverride = screen.getByLabelText("Override Map Name") as HTMLInputElement;
    fireEvent.change(mapOverride, { target: { value: "Ant Tunnel II" } });
    fireEvent.click(screen.getByRole("button", { name: "Apply Session" }));
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Ant Tunnel II" })).toBeInTheDocument();
    });
  });

  it("manages SQLite keybind profiles with click-to-bind and enforces granular opt-in telemetry", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Ant Tunnel II" })).toBeInTheDocument();
    });

    // Keybinds tab: rebind Inventory from I -> B and save named profile
    fireEvent.click(screen.getByRole("button", { name: "Keybinds" }));
    const invSlot = screen.getByRole("button", { name: "Bind Inventory" });
    expect(invSlot.textContent).toBe("I");
    fireEvent.click(invSlot);
    expect(invSlot.textContent).toBe("Press...");
    fireEvent.keyDown(window, { key: "b" });
    expect(invSlot.textContent).toBe("B");

    const profName = screen.getByLabelText(/Profile Name/i) as HTMLInputElement;
    fireEvent.change(profName, { target: { value: "Cleric Alt" } });
    fireEvent.click(screen.getByRole("button", { name: "Save Keybind Profile" }));
    await waitFor(() => {
      expect(screen.getByText(/Cleric Alt/i)).toBeInTheDocument();
    });

    // Data Opt-In tab: defaults to 0 categories opted in; checking EXP/hr previews ONLY exp_rates
    fireEvent.click(screen.getByRole("button", { name: "Data Opt-In" }));
    const preview = screen.getByLabelText("Telemetry payload preview");
    expect(preview.textContent).toMatch(/0 categories opted in/i);

    const expCheckbox = screen.getByLabelText(/Opt-In: Map EXP\/hr/i) as HTMLInputElement;
    expect(expCheckbox.checked).toBe(false);
    fireEvent.click(expCheckbox);
    await waitFor(() => {
      expect(preview.textContent).toMatch(/"exp_rates"/);
    });
    expect(preview.textContent).not.toMatch(/"economy"/);
  });

  it("isolates quests/Safe Sell per character, toggles Click-Through & MeowDB overlay, and triggers Market Watch alerts", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Ant Tunnel II" })).toBeInTheDocument();
    });

    // 1. Click-Through Lock button + Ctrl+Shift+L unlock
    fireEvent.click(screen.getByRole("button", { name: "Lock" }));
    await waitFor(() => {
      expect(screen.getByText(/Click-Through Active/i)).toBeInTheDocument();
    });
    fireEvent.keyDown(window, { key: "L", ctrlKey: true, shiftKey: true });
    await waitFor(() => {
      expect(screen.queryByText(/Click-Through Active/i)).not.toBeInTheDocument();
    });

    // 2. Steam-style MeowDB Overlay button
    fireEvent.click(screen.getByRole("button", { name: "MeowDB" }));
    await waitFor(() => {
      expect(screen.getByText(/MeowDB Overlay Browser Shown/i)).toBeInTheDocument();
    });

    // 3. Multi-character profile isolation: Default has Completed Quests from earlier test -> switch to ClericMule (0 quests!) -> switch back
    fireEvent.click(screen.getByRole("button", { name: /👤 Default/i }));
    expect(screen.getByLabelText("Character profile switcher")).toBeInTheDocument();
    const altInput = screen.getByLabelText("New or alt character name");
    fireEvent.change(altInput, { target: { value: "ClericMule" } });
    fireEvent.click(screen.getByRole("button", { name: /Switch \/ Add Char/i }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /👤 ClericMule/i })).toBeInTheDocument();
    });

    // On ClericMule, Icarus quests are NOT completed, so Jr. Wraith Tablecloth is KEEP 150!
    fireEvent.click(screen.getByRole("button", { name: /Map Buddy/i }));
    fireEvent.click(screen.getByRole("button", { name: /^Safe Sell/i }));
    const searchInput = screen.getByPlaceholderText(/Search monsters, maps, quests, or ETC drops/i);
    fireEvent.change(searchInput, { target: { value: "Jr. Wraith" } });
    await waitFor(() => {
      expect(screen.getByText("KEEP 150")).toBeInTheDocument();
    });

    // Switch back to Default -> Default's Completed Quests restore SAFE TO SELL!
    fireEvent.click(screen.getByRole("button", { name: /^Default \(/i }));
    await waitFor(() => {
      const badges = screen
        .getAllByText("SAFE TO SELL")
        .filter((el) => el.classList.contains("sell-badge"));
      expect(badges.length).toBe(1);
    });

    // 4. Persistent Market Watch alert check & banner dismissal
    fireEvent.click(screen.getByRole("button", { name: /Market Watch/i }));
    expect(screen.getByLabelText("Market watch form")).toBeInTheDocument();
    const pasteBox = screen.getByLabelText("Paste market listing text");
    fireEvent.change(pasteBox, { target: { value: "FM1 Shop: Ilbi Throwing-Stars 8.1m" } });
    fireEvent.click(screen.getByRole("button", { name: "Check Prices" }));
    await waitFor(() => {
      expect(screen.getByText("ALERT HIT")).toBeInTheDocument();
      expect(screen.getByText(/🔔 Market Alert: Ilbi Throwing-Stars/i)).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Dismiss" }));
    await waitFor(() => {
      expect(screen.queryByText("ALERT HIT")).not.toBeInTheDocument();
    });

    // 5. Auto-Pricer: fuzzy-canonicalizes noisy OCR / scrolled item -> MesoWatch + Cozy + MeowDB links
    fireEvent.click(screen.getByRole("button", { name: "Auto-Pricer" }));
    expect(screen.getByLabelText("Inventory hover auto-pricer")).toBeInTheDocument();
    const manualItem = screen.getByLabelText("Manual item or tooltip text");
    fireEvent.change(manualItem, {
      target: {
        value: "Work Gloves (+3) | Weapon Attack: 6 | Upgrades Available: 2",
      },
    });
    fireEvent.click(screen.getByRole("button", { name: "Price Check" }));
    await waitFor(() => {
      const card = screen.getByLabelText("Priced item card");
      expect(within(card).getByText("Work Gloves")).toBeInTheDocument();
      expect(within(card).getByText(/Scrolled \+3/i)).toBeInTheDocument();
      expect(within(card).getByRole("button", { name: "MesoWatch" })).toBeInTheDocument();
      expect(within(card).getByRole("button", { name: "Cozy Market" })).toBeInTheDocument();
    });

    // 6. Structured MCM-* Error Codes & Diagnostic Logs viewer
    fireEvent.click(screen.getByRole("button", { name: "Grind & Econ" }));
    fireEvent.click(screen.getByRole("button", { name: /Logs & Codes/i }));
    const errPanel = screen.getByLabelText("Diagnostic logs and error codes");
    expect(within(errPanel).getAllByText(/MCM-CAP-101/).length).toBeGreaterThanOrEqual(1);
    expect(within(errPanel).getAllByText(/MCM-PRC-301/).length).toBeGreaterThanOrEqual(1);
  });
});
