# Hammera

Hammera is a Rust library and thin CLI demo for household plumbing hydraulic-transient triage. It turns simple observations about pipe bangs, hose whip, toilet chatter, hot-water ticks, pressure readings, and visible motion into a conservative mechanism classification, risk score, safe next checks, and landlord/plumber report copy.

It is **not** leak prediction and does not replace a plumber. Visible moisture, corrosion, high pressure, or water-heater safety-device issues should be escalated.

## Implemented core instruments

- Event/profile data models: `FixtureType`, `ValveClosureSpeed`, `NoiseTiming`, `PipeMaterial`, `DwellingProfile`, `FixtureEvent`, and `ContrastCheck`.
- Deterministic hydraulic-transient classifier for:
  - water hammer / fast valve transient
  - thermal expansion tick
  - fill-valve chatter
  - loose-pipe amplification
  - drain/air gurgle
  - high static pressure suspicion
  - unknown/escalate
- Risk scoring with safety flags for old hoses, visible leaks/moisture, high pressure readings, old shutoffs/corrosion, repeated worsening events, upstairs/high-consequence locations, and renter/landlord documentation needs.
- Action-card generation in plain report text, Markdown, and CSV summary form.

## Install / build

```bash
cargo build --release
cargo install --path .
```

## Library usage

```rust
use hammera::{
    classify_event, DwellingProfile, FixtureEvent, FixtureType,
    NoiseTiming, SoundType, ValveClosureSpeed,
};

let profile = DwellingProfile {
    static_pressure_psi: Some(82),
    renter_or_landlord_context: true,
    ..Default::default()
};

let mut event = FixtureEvent::new(
    FixtureType::Washer,
    NoiseTiming::ImmediateOnShutoff,
    SoundType::HoseWhip,
);
event.closure_speed = ValveClosureSpeed::Fast;
event.visible_motion = true;
event.hose_age_months = Some(72);

let result = classify_event(&profile, &event, &[]);
println!("{} {:?}", result.mechanism, result.risk.band);
```

## CLI demo

```bash
# Default washer fast-shutoff demo
cargo run --

# Hot-water slow tick, Markdown action card
cargo run -- --fixture water-heater --timing hot --sound tick --markdown

# High pressure CSV summary
cargo run -- --fixture faucet --timing random --sound hum --pressure 92 --csv
```

## Tests and verification

```bash
cargo fmt --check
cargo test
cargo build --release
./target/release/hammera --help
```

The test suite includes 10+ unit tests for deterministic triage behavior and 3+ CLI integration tests.

## Safety boundaries

Hammera intentionally avoids instructions to open walls, modify water-heater relief valves, or perform risky plumbing work. It separates transient risk from active leak detection and emits escalation copy when risk factors stack.
