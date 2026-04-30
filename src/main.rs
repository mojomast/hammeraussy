use clap::{Parser, ValueEnum};
use hammera::{
    classify_event, csv_summary, markdown_report, DwellingProfile, FixtureEvent, FixtureType,
    NoiseTiming, SoundType, ValveClosureSpeed,
};

#[derive(Parser)]
#[command(name = "hammera")]
#[command(
    about = "Local hydraulic-transient triage for plumbing noise and leak-risk documentation"
)]
struct Cli {
    /// Fixture/appliance involved in the event
    #[arg(long, value_enum, default_value_t = FixtureArg::Washer)]
    fixture: FixtureArg,

    /// Event timing pattern
    #[arg(long, value_enum, default_value_t = TimingArg::Immediate)]
    timing: TimingArg,

    /// Sound or motion observed
    #[arg(long, value_enum, default_value_t = SoundArg::Bang)]
    sound: SoundArg,

    /// Optional static pressure reading in psi
    #[arg(long)]
    pressure: Option<u16>,

    /// Flexible hose age in months, if relevant
    #[arg(long)]
    hose_age_months: Option<u16>,

    /// Mark visible pipe/hose motion
    #[arg(long)]
    visible_motion: bool,

    /// Mark visible leak or moisture; this escalates safety copy
    #[arg(long)]
    leak_or_moisture: bool,

    /// Output a Markdown action card instead of the short summary
    #[arg(long)]
    markdown: bool,

    /// Output a one-row CSV summary
    #[arg(long)]
    csv: bool,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum FixtureArg {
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

#[derive(Clone, Copy, Debug, ValueEnum)]
enum TimingArg {
    Immediate,
    Delayed,
    Fill,
    Hot,
    Drain,
    Random,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
enum SoundArg {
    Bang,
    Chatter,
    Tick,
    Hum,
    PipeJump,
    HoseWhip,
    WallKnock,
    Gurgle,
    Unknown,
}

fn main() {
    let cli = Cli::parse();
    let profile = DwellingProfile {
        static_pressure_psi: cli.pressure,
        renter_or_landlord_context: true,
        ..Default::default()
    };
    let mut event = FixtureEvent::new(cli.fixture.into(), cli.timing.into(), cli.sound.into());
    event.closure_speed = if matches!(
        cli.fixture,
        FixtureArg::Washer | FixtureArg::Dishwasher | FixtureArg::IceMaker
    ) {
        ValveClosureSpeed::Fast
    } else {
        ValveClosureSpeed::Unknown
    };
    event.hose_age_months = cli.hose_age_months;
    event.visible_motion = cli.visible_motion;
    event.visible_leak_or_moisture = cli.leak_or_moisture;
    event.repeated_or_worsening = matches!(cli.timing, TimingArg::Fill);
    event.multiple_fixtures = cli.pressure.unwrap_or(0) >= 80;

    let result = classify_event(&profile, &event, &[]);
    if cli.csv {
        print!("{}", csv_summary(&result));
    } else if cli.markdown {
        print!("{}", markdown_report(&result));
    } else {
        println!("Mechanism: {}", result.mechanism);
        println!("Confidence: {}", result.confidence);
        println!("Risk score: {} ({:?})", result.risk.score, result.risk.band);
        println!(
            "Top action: {}",
            result
                .recommended_actions
                .first()
                .map(String::as_str)
                .unwrap_or("document another event")
        );
    }
}

impl From<FixtureArg> for FixtureType {
    fn from(value: FixtureArg) -> Self {
        match value {
            FixtureArg::Washer => Self::Washer,
            FixtureArg::Dishwasher => Self::Dishwasher,
            FixtureArg::Toilet => Self::Toilet,
            FixtureArg::Faucet => Self::Faucet,
            FixtureArg::Shower => Self::Shower,
            FixtureArg::IceMaker => Self::IceMaker,
            FixtureArg::WaterHeater => Self::WaterHeater,
            FixtureArg::OutdoorSpigot => Self::OutdoorSpigot,
            FixtureArg::Unknown => Self::Unknown,
        }
    }
}

impl From<TimingArg> for NoiseTiming {
    fn from(value: TimingArg) -> Self {
        match value {
            TimingArg::Immediate => Self::ImmediateOnShutoff,
            TimingArg::Delayed => Self::DelayedSeconds,
            TimingArg::Fill => Self::RepeatedDuringFill,
            TimingArg::Hot => Self::AfterHotWaterHeating,
            TimingArg::Drain => Self::DuringDrainOrGurgle,
            TimingArg::Random => Self::RandomNoFlowContext,
        }
    }
}

impl From<SoundArg> for SoundType {
    fn from(value: SoundArg) -> Self {
        match value {
            SoundArg::Bang => Self::SingleBang,
            SoundArg::Chatter => Self::RapidChatter,
            SoundArg::Tick => Self::SlowTick,
            SoundArg::Hum => Self::Hum,
            SoundArg::PipeJump => Self::PipeJump,
            SoundArg::HoseWhip => Self::HoseWhip,
            SoundArg::WallKnock => Self::WallKnock,
            SoundArg::Gurgle => Self::Gurgle,
            SoundArg::Unknown => Self::Unknown,
        }
    }
}
