import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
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

    fireEvent.click(screen.getByRole("button", { name: "Bar" }));
    expect(screen.getByLabelText("Compact farming bar")).toBeInTheDocument();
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

  it("supports all 1st-2nd job Classic class economy skills across Warrior, Bowman, Mage, and Thief", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Class Skills" }));
    expect(screen.getByLabelText("Class branch selector")).toBeInTheDocument();

    // Default Thief (Assassin): Crit Chance = 0.2, Bandit switches to Nimble Recovery
    const critInput = screen.getByLabelText(/Crit Chance/i) as HTMLInputElement;
    expect(critInput.value).toBe("0.2");
    fireEvent.click(screen.getByRole("button", { name: "Bandit" }));
    expect(screen.getByLabelText(/Nimble Recovery/i)).toBeInTheDocument();

    // Warrior: Improved HP Item Bonus % defaults to Max Lv 15 (50%)
    fireEvent.click(screen.getByRole("button", { name: "Warrior" }));
    const impHp = screen.getByLabelText(/Improved HP Item Bonus %/i) as HTMLInputElement;
    expect(impHp.value).toBe("50");

    // Bowman: Soul Arrow toggle
    fireEvent.click(screen.getByRole("button", { name: "Bowman" }));
    const soulArrow = screen.getByLabelText(/Soul Arrow Active/i) as HTMLInputElement;
    expect(soulArrow.checked).toBe(true);

    // Mage: MP Eater starts at 0 and can be set to 180 and back to 0 cleanly
    fireEvent.click(screen.getByRole("button", { name: "Mage" }));
    const mpEater = screen.getByLabelText("MP Eater Max Restore") as HTMLInputElement;
    expect(mpEater.value).toBe("0");
    fireEvent.change(mpEater, { target: { value: "180" } });
    expect(mpEater.value).toBe("180");
    fireEvent.change(mpEater, { target: { value: "0" } });
    expect(mpEater.value).toBe("0");

    // Drain tucked under Other / Niche Skills at 0
    const drainInput = screen.getByLabelText(/Drain \/ Life-Steal/i) as HTMLInputElement;
    expect(drainInput.value).toBe("0");
  });

  it("switches across RuneLite QoL plugins: Map Buddy, Safe Sell, and Timers & Hit%", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    // Map Buddy plugin: For You spot recommendations + BFS portal routes
    fireEvent.click(screen.getByRole("button", { name: /Map Buddy/i }));
    await waitFor(() => {
      expect(screen.getAllByText(/Subway Line 1 <Area 3>/i).length).toBeGreaterThanOrEqual(1);
    });
    expect(screen.getByText(/Route: Forgotten Hollow → Kerning City/i)).toBeInTheDocument();

    // Safe Sell plugin: Tablecloth needs 100 for Icarus -> checking quest flips to SAFE TO SELL
    fireEvent.click(screen.getByRole("button", { name: "Safe Sell" }));
    const filterInput = screen.getByPlaceholderText(/Filter ETC drops/i);
    fireEvent.change(filterInput, { target: { value: "Tablecloth" } });
    expect(screen.getByText("KEEP 100")).toBeInTheDocument();
    const icarusCheckboxes = screen.getAllByLabelText(/Icarus and the Flying Pill/i);
    fireEvent.click(icarusCheckboxes[0]);
    await waitFor(() => {
      expect(screen.getByText("SAFE TO SELL")).toBeInTheDocument();
    });

    // Timers & Hit% plugin: Start Haste infobox timer + 100% Hit Accuracy calculator
    fireEvent.click(screen.getByRole("button", { name: /Timers & Hit%/i }));
    fireEvent.click(screen.getByRole("button", { name: /Haste/i }));
    expect(screen.getByText(/3m 20s/i)).toBeInTheDocument();
    expect(screen.getByText(/100% Hit-Rate Accuracy Calculator/i)).toBeInTheDocument();
  });

  it("pauses/resumes, resets into Session Log, and saves Session settings", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Pause" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Resume" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /Session Log \(3\)/i })).toBeInTheDocument();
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
});
