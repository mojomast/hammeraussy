//! Hammera: deterministic household hydraulic-transient triage.
//!
//! The library intentionally stays local and conservative: it classifies
//! observed plumbing-noise events, separates transient risk from leak detection,
//! and generates safe action/report copy without pretending to replace pressure
//! gauges or licensed plumbing work.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureType {
    Washer,
    Dishwasher,
    Toilet,
    Faucet,
    Shower,
    IceMaker,
    WaterHeater,
    OutdoorSpigot,
    Unknown,
}

impl FixtureType {
    pub fn is_fast_solenoid(self) -> bool {
        matches!(self, Self::Washer | Self::Dishwasher | Self::IceMaker)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValveClosureSpeed {
    Fast,
    Normal,
    Slow,
    NotApplicable,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoiseTiming {
    ImmediateOnShutoff,
    DelayedSeconds,
    RepeatedDuringFill,
    AfterHotWaterHeating,
    DuringDrainOrGurgle,
    RandomNoFlowContext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundType {
    SingleBang,
    RapidChatter,
    SlowTick,
    Hum,
    PipeJump,
    HoseWhip,
    WallKnock,
    Gurgle,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipeMaterial {
    Copper,
    Pex,
    Cpvc,
    Galvanized,
    Mixed,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotColdContext {
    Hot,
    Cold,
    Both,
    DrainOnly,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingAgeBand {
    Newer0To10,
    Middle11To40,
    Older41Plus,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DwellingProfile {
    pub building_age: BuildingAgeBand,
    pub pipe_material: PipeMaterial,
    pub pressure_regulator_known: Option<bool>,
    pub expansion_tank_known: Option<bool>,
    pub static_pressure_psi: Option<u16>,
    pub accessible_pipe_notes: String,
    pub renter_or_landlord_context: bool,
}

impl Default for DwellingProfile {
    fn default() -> Self {
        Self {
            building_age: BuildingAgeBand::Unknown,
            pipe_material: PipeMaterial::Unknown,
            pressure_regulator_known: None,
            expansion_tank_known: None,
            static_pressure_psi: None,
            accessible_pipe_notes: String::new(),
            renter_or_landlord_context: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureEvent {
    pub fixture: FixtureType,
    pub closure_speed: ValveClosureSpeed,
    pub timing: NoiseTiming,
    pub sound: SoundType,
    pub hot_cold: HotColdContext,
    pub visible_motion: bool,
    pub upstairs_or_risk_location: bool,
    pub hose_age_months: Option<u16>,
    pub repeated_or_worsening: bool,
    pub multiple_fixtures: bool,
    pub visible_leak_or_moisture: bool,
    pub old_shutoffs_or_corrosion: bool,
    pub notes: String,
}

impl FixtureEvent {
    pub fn new(fixture: FixtureType, timing: NoiseTiming, sound: SoundType) -> Self {
        Self {
            fixture,
            closure_speed: ValveClosureSpeed::Unknown,
            timing,
            sound,
            hot_cold: HotColdContext::Unknown,
            visible_motion: false,
            upstairs_or_risk_location: false,
            hose_age_months: None,
            repeated_or_worsening: false,
            multiple_fixtures: false,
            visible_leak_or_moisture: false,
            old_shutoffs_or_corrosion: false,
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContrastCheck {
    pub test_type: String,
    pub result: String,
    pub supports: Option<Mechanism>,
    pub confidence_delta: i8,
    pub safety_notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mechanism {
    WaterHammer,
    ThermalExpansionTick,
    FillValveChatter,
    LoosePipeAmplification,
    DrainAirGurgle,
    HighStaticPressure,
    UnknownEscalate,
}

impl fmt::Display for Mechanism {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::WaterHammer => "water hammer / fast valve transient",
            Self::ThermalExpansionTick => "thermal expansion tick",
            Self::FillValveChatter => "fill-valve chatter or oscillation",
            Self::LoosePipeAmplification => "loose-pipe amplification",
            Self::DrainAirGurgle => "drain/air gurgle",
            Self::HighStaticPressure => "high static pressure suspicion",
            Self::UnknownEscalate => "unknown / escalate if persistent",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    Low,
    Medium,
    High,
}

impl fmt::Display for Confidence {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskScore {
    pub score: u8,
    pub band: RiskBand,
    pub safety_flags: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskBand {
    Low,
    Watch,
    Elevated,
    Escalate,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriageResult {
    pub mechanism: Mechanism,
    pub confidence: Confidence,
    pub risk: RiskScore,
    pub evidence_factors: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub do_not_do: Vec<String>,
    pub report_snippet: String,
}

#[derive(Default, Debug, Clone, Copy)]
struct Scores {
    hammer: i16,
    thermal: i16,
    chatter: i16,
    loose: i16,
    drain: i16,
    pressure: i16,
}

pub fn classify_event(
    profile: &DwellingProfile,
    event: &FixtureEvent,
    checks: &[ContrastCheck],
) -> TriageResult {
    let mut scores = Scores::default();
    let mut evidence = Vec::new();

    match event.timing {
        NoiseTiming::ImmediateOnShutoff => {
            scores.hammer += 4;
            evidence.push("noise occurs immediately after flow stops".into());
        }
        NoiseTiming::RepeatedDuringFill => {
            scores.chatter += 5;
            evidence.push("repeated sound during a fill cycle".into());
        }
        NoiseTiming::AfterHotWaterHeating => {
            scores.thermal += 5;
            scores.hammer -= 2;
            evidence.push("slow event follows hot-water heating/use".into());
        }
        NoiseTiming::DuringDrainOrGurgle => {
            scores.drain += 5;
            evidence.push("event is tied to drain/air movement rather than supply shutoff".into());
        }
        NoiseTiming::RandomNoFlowContext => {
            scores.hammer -= 2;
            scores.pressure += 1;
            evidence.push("no clear flow-change context, lowering transient confidence".into());
        }
        NoiseTiming::DelayedSeconds => {
            scores.thermal += 1;
            scores.loose += 1;
            evidence.push("delayed timing weakens classic water-hammer diagnosis".into());
        }
    }

    match event.sound {
        SoundType::SingleBang => scores.hammer += 2,
        SoundType::PipeJump | SoundType::WallKnock => {
            scores.loose += 3;
            scores.hammer += 1;
            evidence.push("pipe/wall movement amplifies the event".into());
        }
        SoundType::HoseWhip => {
            scores.hammer += 2;
            scores.loose += 2;
            evidence.push("hose whip suggests impulse loading at a flexible connector".into());
        }
        SoundType::RapidChatter => scores.chatter += 3,
        SoundType::SlowTick => {
            scores.thermal += 3;
            scores.hammer -= 2;
        }
        SoundType::Gurgle => scores.drain += 3,
        SoundType::Hum => scores.pressure += 1,
        SoundType::Unknown => {}
    }

    if event.closure_speed == ValveClosureSpeed::Fast || event.fixture.is_fast_solenoid() {
        scores.hammer += 2;
        evidence.push("fixture commonly closes quickly or by solenoid".into());
    }
    if event.visible_motion {
        scores.loose += 3;
        evidence.push("visible pipe/hose motion was reported".into());
    }
    if event.multiple_fixtures {
        scores.pressure += 3;
        evidence.push(
            "similar events at multiple fixtures suggest whole-house pressure/support context"
                .into(),
        );
    }
    if let Some(psi) = profile.static_pressure_psi {
        if psi >= 80 {
            scores.pressure += 5;
            scores.hammer += 1;
            evidence.push(format!("static pressure reading of {psi} psi is at/above common residential concern threshold"));
        } else if psi >= 70 {
            scores.pressure += 2;
            evidence.push(format!(
                "static pressure reading of {psi} psi is worth monitoring"
            ));
        }
    }
    if event.hot_cold == HotColdContext::Hot && event.timing == NoiseTiming::AfterHotWaterHeating {
        scores.thermal += 2;
    }

    for check in checks {
        if let Some(mech) = check.supports {
            add_score(&mut scores, mech, check.confidence_delta as i16);
            evidence.push(format!(
                "contrast check '{}': {}",
                check.test_type, check.result
            ));
        }
    }

    let (mechanism, winning_score) = best_score(scores);
    let confidence = confidence_for(winning_score, &evidence, event, profile);
    let risk = score_risk(profile, event, mechanism);
    let recommended_actions = recommended_actions(profile, event, mechanism, &risk);
    let do_not_do = conservative_boundaries();
    let report_snippet = report(
        profile,
        event,
        mechanism,
        confidence,
        &risk,
        &evidence,
        &recommended_actions,
    );

    TriageResult {
        mechanism,
        confidence,
        risk,
        evidence_factors: evidence,
        recommended_actions,
        do_not_do,
        report_snippet,
    }
}

fn add_score(scores: &mut Scores, mechanism: Mechanism, delta: i16) {
    match mechanism {
        Mechanism::WaterHammer => scores.hammer += delta,
        Mechanism::ThermalExpansionTick => scores.thermal += delta,
        Mechanism::FillValveChatter => scores.chatter += delta,
        Mechanism::LoosePipeAmplification => scores.loose += delta,
        Mechanism::DrainAirGurgle => scores.drain += delta,
        Mechanism::HighStaticPressure => scores.pressure += delta,
        Mechanism::UnknownEscalate => {}
    }
}

fn best_score(s: Scores) -> (Mechanism, i16) {
    let candidates = [
        (Mechanism::WaterHammer, s.hammer),
        (Mechanism::ThermalExpansionTick, s.thermal),
        (Mechanism::FillValveChatter, s.chatter),
        (Mechanism::LoosePipeAmplification, s.loose),
        (Mechanism::DrainAirGurgle, s.drain),
        (Mechanism::HighStaticPressure, s.pressure),
    ];
    let best = candidates
        .into_iter()
        .max_by_key(|(_, score)| *score)
        .unwrap();
    if best.1 < 3 {
        (Mechanism::UnknownEscalate, best.1)
    } else {
        best
    }
}

fn confidence_for(
    score: i16,
    evidence: &[String],
    event: &FixtureEvent,
    profile: &DwellingProfile,
) -> Confidence {
    let mut adjusted = score + evidence.len().min(4) as i16;
    if event.visible_leak_or_moisture || profile.static_pressure_psi.unwrap_or(0) >= 90 {
        adjusted += 1;
    }
    match adjusted {
        i if i >= 9 => Confidence::High,
        i if i >= 5 => Confidence::Medium,
        _ => Confidence::Low,
    }
}

pub fn score_risk(
    profile: &DwellingProfile,
    event: &FixtureEvent,
    mechanism: Mechanism,
) -> RiskScore {
    let mut score: u16 = 10;
    let mut flags = Vec::new();

    if let Some(months) = event.hose_age_months {
        if months >= 60 {
            score += 25;
            flags.push(format!(
                "flexible hose age is {months} months; replacement/inspection priority is high"
            ));
        } else if months >= 36 {
            score += 12;
            flags.push(format!(
                "flexible hose age is {months} months; monitor and plan replacement"
            ));
        }
    }
    if event.visible_leak_or_moisture {
        score += 45;
        flags.push(
            "visible leak/moisture reported: treat as active water-risk, not just noise".into(),
        );
    }
    if let Some(psi) = profile.static_pressure_psi {
        if psi >= 90 {
            score += 35;
            flags.push(format!("static pressure {psi} psi is unusually high; request professional pressure/regulator check"));
        } else if psi >= 80 {
            score += 22;
            flags.push(format!(
                "static pressure {psi} psi is high enough to escalate pressure evaluation"
            ));
        } else if psi >= 70 {
            score += 8;
            flags.push(format!("static pressure {psi} psi is a monitoring factor"));
        }
    }
    if event.old_shutoffs_or_corrosion {
        score += 15;
        flags.push("old shutoffs/corrosion increase repair and leak consequences".into());
    }
    if event.repeated_or_worsening {
        score += 15;
        flags.push("events are repeated or worsening".into());
    }
    if event.visible_motion || event.sound == SoundType::HoseWhip {
        score += 12;
        flags.push("visible motion/hose whip suggests impulse fatigue".into());
    }
    if event.upstairs_or_risk_location {
        score += 10;
        flags.push("upstairs or high-consequence location raises damage concern".into());
    }
    if matches!(
        mechanism,
        Mechanism::WaterHammer | Mechanism::HighStaticPressure | Mechanism::LoosePipeAmplification
    ) {
        score += 8;
    }
    if profile.renter_or_landlord_context && !flags.is_empty() {
        flags.push("document observations for landlord/property manager".into());
    }

    let score = score.min(100) as u8;
    let band = match score {
        0..=24 => RiskBand::Low,
        25..=49 => RiskBand::Watch,
        50..=74 => RiskBand::Elevated,
        _ => RiskBand::Escalate,
    };
    RiskScore {
        score,
        band,
        safety_flags: flags,
    }
}

pub fn recommended_actions(
    profile: &DwellingProfile,
    event: &FixtureEvent,
    mechanism: Mechanism,
    risk: &RiskScore,
) -> Vec<String> {
    let mut actions: Vec<String> = Vec::new();
    if event.visible_leak_or_moisture {
        actions.push("Stop using the affected fixture if safe, protect belongings, and contact a plumber/landlord promptly.".into());
    }
    match mechanism {
        Mechanism::WaterHammer => {
            actions.push("Log which fast-closing fixture triggers the bang and whether hot/cold/both lines are involved.".into());
            actions.push("For washers/dishwashers/ice makers, discuss fixture-local hammer arrestors with a qualified plumber before opening walls.".into());
        }
        Mechanism::ThermalExpansionTick => {
            actions.push("Compare hot-water use versus cold-only use; slow ticks after heating fit expansion more than water hammer.".into());
            actions.push("If pressure rises after water heating or relief valves drip, ask a professional to check expansion control.".into());
        }
        Mechanism::FillValveChatter => {
            actions.push("Inspect/replace the fixture fill valve or supply washer if accessible and within your skill level.".into());
            actions.push(
                "Record whether chatter happens only during fill rather than at shutoff.".into(),
            );
        }
        Mechanism::LoosePipeAmplification => {
            actions.push("Where pipes are already accessible, look for safe pipe support/strapping opportunities without cutting walls.".into());
            actions.push("Pair support fixes with the underlying trigger; strapping alone may not solve high pressure or valve slam.".into());
        }
        Mechanism::DrainAirGurgle => {
            actions.push("Treat gurgle as a drain/vent observation; note fixture order, slow drains, and odors for a plumber.".into());
        }
        Mechanism::HighStaticPressure => {
            actions.push("Request or perform a gauge-based static-pressure check; pressure control is distinct from arrestors.".into());
            actions.push("If pressure is high, ask about regulator condition before adding random arrestors.".into());
        }
        Mechanism::UnknownEscalate => {
            actions.push("Collect one or two contrast checks: slow-close vs fast-close, hot vs cold, and one fixture vs many.".into());
            actions.push("Escalate if events worsen, moisture appears, or the sound lacks a clear safe explanation.".into());
        }
    }
    if event.hose_age_months.unwrap_or(0) >= 60 || event.sound == SoundType::HoseWhip {
        actions.push("Inspect and plan replacement of old flexible supply hoses, especially at washer/dishwasher locations.".into());
    }
    if profile.static_pressure_psi.unwrap_or(0) >= 80
        && !actions.iter().any(|a| a.contains("static-pressure"))
    {
        actions.push("Share the pressure reading with a plumber/landlord and ask whether the regulator or expansion tank needs evaluation.".into());
    }
    if matches!(risk.band, RiskBand::Escalate) {
        actions.push("Because risk flags are stacked, prefer professional/landlord escalation over DIY experimentation.".into());
    }
    actions
}

pub fn conservative_boundaries() -> Vec<String> {
    vec![
        "Do not open walls or ceilings just to chase a sound without professional guidance.".into(),
        "Do not disable, cap, or modify water-heater relief valves or other safety devices.".into(),
        "Do not assume noise predicts or rules out a leak; visible moisture changes the priority immediately.".into(),
        "Do not install random arrestors as a substitute for checking high static pressure when multiple fixtures are involved.".into(),
    ]
}

pub fn report(
    profile: &DwellingProfile,
    event: &FixtureEvent,
    mechanism: Mechanism,
    confidence: Confidence,
    risk: &RiskScore,
    evidence: &[String],
    actions: &[String],
) -> String {
    let pressure = profile
        .static_pressure_psi
        .map(|p| format!("{p} psi"))
        .unwrap_or_else(|| "unknown".into());
    format!(
        "Hammera plumbing transient report\nMechanism: {mechanism}\nConfidence: {confidence}\nRisk: {:?} ({} / 100)\nFixture: {:?}; timing: {:?}; sound: {:?}; pressure: {pressure}\nEvidence: {}\nRecommended next checks: {}\nSafety note: this is triage, not a leak guarantee or a substitute for licensed plumbing advice.",
        risk.band,
        risk.score,
        event.fixture,
        event.timing,
        event.sound,
        if evidence.is_empty() { "none supplied".into() } else { evidence.join("; ") },
        if actions.is_empty() { "document another event".into() } else { actions.join(" | ") },
    )
}

pub fn markdown_report(result: &TriageResult) -> String {
    format!(
        "# Hammera Action Card\n\n**Likely mechanism:** {}\n\n**Confidence:** {}\n\n**Risk score:** {} ({:?})\n\n## Evidence\n{}\n\n## Safe next checks\n{}\n\n## What not to do\n{}\n",
        result.mechanism,
        result.confidence,
        result.risk.score,
        result.risk.band,
        bullets(&result.evidence_factors),
        bullets(&result.recommended_actions),
        bullets(&result.do_not_do),
    )
}

pub fn csv_summary(result: &TriageResult) -> String {
    format!(
        "mechanism,confidence,risk_score,risk_band,flags\n\"{}\",{},{},{:?},\"{}\"\n",
        result.mechanism,
        result.confidence,
        result.risk.score,
        result.risk.band,
        result.risk.safety_flags.join("; ").replace('"', "'")
    )
}

fn bullets(items: &[String]) -> String {
    if items.is_empty() {
        return "- none".into();
    }
    items
        .iter()
        .map(|s| format!("- {s}"))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn demo_washer_event() -> TriageResult {
    let profile = DwellingProfile {
        building_age: BuildingAgeBand::Middle11To40,
        pipe_material: PipeMaterial::Copper,
        pressure_regulator_known: Some(false),
        expansion_tank_known: None,
        static_pressure_psi: Some(82),
        accessible_pipe_notes: "laundry pipes visible behind washer".into(),
        renter_or_landlord_context: true,
    };
    let mut event = FixtureEvent::new(
        FixtureType::Washer,
        NoiseTiming::ImmediateOnShutoff,
        SoundType::HoseWhip,
    );
    event.closure_speed = ValveClosureSpeed::Fast;
    event.visible_motion = true;
    event.hose_age_months = Some(72);
    event.upstairs_or_risk_location = true;
    event.repeated_or_worsening = true;
    classify_event(&profile, &event, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_profile() -> DwellingProfile {
        DwellingProfile::default()
    }

    #[test]
    fn washer_immediate_bang_classifies_water_hammer() {
        let mut e = FixtureEvent::new(
            FixtureType::Washer,
            NoiseTiming::ImmediateOnShutoff,
            SoundType::SingleBang,
        );
        e.closure_speed = ValveClosureSpeed::Fast;
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::WaterHammer);
        assert!(r.evidence_factors.iter().any(|x| x.contains("flow stops")));
    }

    #[test]
    fn hot_slow_tick_reduces_false_hammer() {
        let mut e = FixtureEvent::new(
            FixtureType::WaterHeater,
            NoiseTiming::AfterHotWaterHeating,
            SoundType::SlowTick,
        );
        e.hot_cold = HotColdContext::Hot;
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::ThermalExpansionTick);
    }

    #[test]
    fn toilet_fill_chatter_detected() {
        let e = FixtureEvent::new(
            FixtureType::Toilet,
            NoiseTiming::RepeatedDuringFill,
            SoundType::RapidChatter,
        );
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::FillValveChatter);
    }

    #[test]
    fn visible_motion_can_make_loose_pipe_primary() {
        let mut e = FixtureEvent::new(
            FixtureType::Faucet,
            NoiseTiming::DelayedSeconds,
            SoundType::WallKnock,
        );
        e.visible_motion = true;
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::LoosePipeAmplification);
    }

    #[test]
    fn gurgle_is_drain_air_not_hammer() {
        let e = FixtureEvent::new(
            FixtureType::Shower,
            NoiseTiming::DuringDrainOrGurgle,
            SoundType::Gurgle,
        );
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::DrainAirGurgle);
    }

    #[test]
    fn high_pressure_many_fixtures_detected() {
        let p = DwellingProfile {
            static_pressure_psi: Some(92),
            ..Default::default()
        };
        let mut e = FixtureEvent::new(
            FixtureType::Faucet,
            NoiseTiming::RandomNoFlowContext,
            SoundType::Hum,
        );
        e.multiple_fixtures = true;
        let r = classify_event(&p, &e, &[]);
        assert_eq!(r.mechanism, Mechanism::HighStaticPressure);
        assert!(r.risk.safety_flags.iter().any(|f| f.contains("92 psi")));
    }

    #[test]
    fn unknown_when_context_is_weak() {
        let e = FixtureEvent::new(
            FixtureType::Unknown,
            NoiseTiming::RandomNoFlowContext,
            SoundType::Unknown,
        );
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.mechanism, Mechanism::UnknownEscalate);
        assert_eq!(r.confidence, Confidence::Low);
    }

    #[test]
    fn old_hose_escalates_risk() {
        let mut e = FixtureEvent::new(
            FixtureType::Washer,
            NoiseTiming::ImmediateOnShutoff,
            SoundType::HoseWhip,
        );
        e.hose_age_months = Some(84);
        e.upstairs_or_risk_location = true;
        e.visible_motion = true;
        let r = classify_event(&base_profile(), &e, &[]);
        assert!(r.risk.score >= 60);
        assert!(r
            .recommended_actions
            .iter()
            .any(|a| a.contains("flexible supply hoses")));
    }

    #[test]
    fn visible_moisture_forces_escalation_band() {
        let mut e = FixtureEvent::new(
            FixtureType::Dishwasher,
            NoiseTiming::ImmediateOnShutoff,
            SoundType::SingleBang,
        );
        e.visible_leak_or_moisture = true;
        e.old_shutoffs_or_corrosion = true;
        e.repeated_or_worsening = true;
        let r = classify_event(&base_profile(), &e, &[]);
        assert_eq!(r.risk.band, RiskBand::Escalate);
        assert!(r.recommended_actions[0].contains("Stop using"));
    }

    #[test]
    fn contrast_check_can_shift_to_thermal() {
        let e = FixtureEvent::new(
            FixtureType::Faucet,
            NoiseTiming::DelayedSeconds,
            SoundType::SlowTick,
        );
        let check = ContrastCheck {
            test_type: "hot-vs-cold".into(),
            result: "only after hot use".into(),
            supports: Some(Mechanism::ThermalExpansionTick),
            confidence_delta: 4,
            safety_notes: String::new(),
        };
        let r = classify_event(&base_profile(), &e, &[check]);
        assert_eq!(r.mechanism, Mechanism::ThermalExpansionTick);
        assert!(r.evidence_factors.iter().any(|x| x.contains("hot-vs-cold")));
    }

    #[test]
    fn reports_contain_safety_boundaries() {
        let r = demo_washer_event();
        let md = markdown_report(&r);
        assert!(md.contains("What not to do"));
        assert!(md.contains("Do not open walls"));
        assert!(r.report_snippet.contains("not a leak guarantee"));
    }

    #[test]
    fn csv_summary_has_expected_header_and_mechanism() {
        let r = demo_washer_event();
        let csv = csv_summary(&r);
        assert!(csv.starts_with("mechanism,confidence,risk_score"));
        assert!(csv.contains("water hammer"));
    }
}
