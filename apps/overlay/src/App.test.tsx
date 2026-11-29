import { cleanup, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App";
import { Sparkline } from "./components/Sparkline";

afterEach(() => {
  cleanup();
});

describe("Sparkline component", () => {
  it("renders empty placeholder with fewer than 2 samples", () => {
    render(<Sparkline samples={[{ elapsed_secs: 0, exp_per_hr: 100000, net_mesos_per_hr: 5000 }]} />);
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
  it("renders live telemetry, component health status pills, and switches across Expanded, Card, and Bar modes", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });
    expect(screen.getByText("LV 49")).toBeInTheDocument();

    // Component health status pills are visible in normal mode while Dev Inspector is tucked away
    const pillsBar = screen.getByLabelText("Component health pills");
    expect(pillsBar).toBeInTheDocument();
    expect(screen.getByText(/HUD: Glyph/i)).toBeInTheDocument();
    expect(screen.getByText(/Map: Locked/i)).toBeInTheDocument();
    expect(screen.getByText(/Party: 1p Auto/i)).toBeInTheDocument();
    expect(screen.getByText(/Mesos: Synced/i)).toBeInTheDocument();
    expect(screen.queryByText(/Frame Inspector/i)).not.toBeInTheDocument();

    // Switch to compact Card mode (pills stay visible, drawer disappears)
    fireEvent.click(screen.getByRole("button", { name: "Card" }));
    expect(screen.getByLabelText("Component health pills")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Session Log/i })).not.toBeInTheDocument();

    // Switch to ultra-slim Bar mode
    fireEvent.click(screen.getByRole("button", { name: "Bar" }));
    expect(screen.getByLabelText("Compact farming bar")).toBeInTheDocument();

    // Return to Full mode
    fireEvent.click(screen.getByRole("button", { name: "Full" }));
    expect(screen.getByRole("button", { name: /Session Log/i })).toBeInTheDocument();
  });

  it("toggles pause/resume and switches across Log and Economics tabs", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    const pauseBtn = screen.getByRole("button", { name: "Pause" });
    fireEvent.click(pauseBtn);
    await waitFor(() => {
      expect(screen.getByRole("button", { name: "Resume" })).toBeInTheDocument();
    });

    // Switch to Session Log tab and verify seeded runs
    fireEvent.click(screen.getByRole("button", { name: /Session Log/i }));
    expect(screen.getByText("Lorang and Clang")).toBeInTheDocument();

    // Switch to Economics tab and update MP per cast
    fireEvent.click(screen.getByRole("button", { name: "Economics" }));
    const mpInput = screen.getByLabelText("MP per Cast") as HTMLInputElement;
    fireEvent.change(mpInput, { target: { value: "20" } });
    expect(mpInput.value).toBe("20");
    fireEvent.click(screen.getByRole("button", { name: "Apply Economics Profile" }));
    await waitFor(() => {
      expect(mpInput.value).toBe("20");
    });

    // Resetting session archives current run into Session Log
    fireEvent.click(screen.getByRole("button", { name: "Reset" }));
    await waitFor(() => {
      expect(screen.getByRole("button", { name: /Session Log \(3\)/i })).toBeInTheDocument();
    });
  });

  it("toggles Dev Mode to reveal Frame Inspector, dual ROI crops, WASM self-test, and PNG inspector", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });
    expect(screen.getByRole("button", { name: "Capture Window" })).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: /Run 24-Case WASM Self-Test/i })).not.toBeInTheDocument();

    // Enable Dev Mode via header button
    fireEvent.click(screen.getByRole("button", { name: "Dev" }));
    expect(screen.getByText(/Frame Inspector/i)).toBeInTheDocument();
    expect(screen.getByText(/DEV MODE/i)).toBeInTheDocument();
    expect(screen.getByText(/Bottom Status Mask/i)).toBeInTheDocument();
    expect(screen.getByText(/Minimap Title Crop/)).toBeInTheDocument();
    expect(screen.getByRole("button", { name: /Run 24-Case WASM Self-Test/i })).toBeInTheDocument();
    expect(screen.getByLabelText(/Inspect PNG Screenshot/i)).toBeInTheDocument();

    // Disable Dev Mode and confirm technical inspector hides cleanly
    fireEvent.click(screen.getByRole("button", { name: "Dev" }));
    expect(screen.queryByText(/Frame Inspector/i)).not.toBeInTheDocument();

    // Switch to ultra-compact Mini corner pill and expand back
    fireEvent.click(screen.getByRole("button", { name: "Mini" }));
    expect(screen.getByLabelText("Mini corner pill")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "+" }));
    expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
  });

  it("exposes Session parity controls (Auto-Pause, No Reset, Party, Class, Map override)", async () => {
    render(<App />);
    await waitFor(() => {
      expect(screen.getByRole("heading", { name: "Forgotten Hollow" })).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole("button", { name: "Session" }));
    const autoPause = screen.getByLabelText("Auto-Pause Inactivity") as HTMLSelectElement;
    expect(autoPause.value).toBe("15000");
    fireEvent.change(autoPause, { target: { value: "30000" } });

    const party = screen.getByLabelText("Party Size") as HTMLSelectElement;
    fireEvent.change(party, { target: { value: "4" } });

    const noReset = screen.getByLabelText(/No Reset on map change/i) as HTMLInputElement;
    fireEvent.click(noReset);
    expect(noReset.checked).toBe(true);

    const mapOverride = screen.getByLabelText("Override Map Name") as HTMLInputElement;
    fireEvent.change(mapOverride, { target: { value: "Ant Tunnel II" } });

    fireEvent.click(screen.getByRole("button", { name: "Apply Session" }));
    await waitFor(() => {
      expect(screen.getByText("Ant Tunnel II")).toBeInTheDocument();
    });
  });
});
