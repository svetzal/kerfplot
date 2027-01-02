//! Resolve workshop presets once, so saved jobs carry their own feed rates.
use clap::{Args, Subcommand, ValueEnum};
use kerfplot_core::{Axis, Entry, Job, Operation, Origin};

#[derive(Clone, Copy, ValueEnum)]
pub enum Machine {
    #[value(name = "snapmaker-a350-50w")]
    FiftyWatt,
    #[value(name = "snapmaker-a350-200w")]
    TwoHundredWatt,
}

impl Machine {
    pub fn feeds(self) -> (f64, f64) {
        match self {
            Self::FiftyWatt => kerfplot_core::A350_50W,
            Self::TwoHundredWatt => kerfplot_core::A350_200W,
        }
    }
}

#[derive(Args)]
pub struct Setup {
    /// Historical feed preset only. Verify against the machine, cutter and stock.
    #[arg(long)]
    machine: Machine,
    /// Positive depth below the surface (mm).
    #[arg(long)]
    depth: f64,
    /// Cutter diameter (mm).
    #[arg(long, default_value = "3.175")]
    tool_diameter: f64,
    /// Maximum depth per pass (default 1 mm, or 0.3 mm per helical revolution).
    #[arg(long)]
    step_down: Option<f64>,
    /// Retract height above the surface (mm).
    #[arg(long, default_value = "5")]
    clearance: f64,
    /// Override cutting feed (mm/min).
    #[arg(long)]
    feed: Option<f64>,
    /// Override entry feed (mm/min).
    #[arg(long)]
    entry_feed: Option<f64>,
    /// Auto selects a ramp for slots and a helix elsewhere.
    #[arg(long,default_value="auto",value_parser=["auto","helix","ramp","plunge"])]
    entry: String,
    /// Confirm the cutter supports vertical cutting. Required for --entry plunge.
    #[arg(long)]
    plunge_capable: bool,
    /// Plunge feed (mm/min).
    #[arg(long, default_value = "30")]
    plunge_feed: f64,
}

impl Setup {
    fn resolve(self, origin: Origin, operation: Operation) -> Job {
        let (feed, entry) = self.machine.feeds();
        Job {
            operation,
            origin,
            depth: self.depth,
            tool_diameter: self.tool_diameter,
            step_down: self.step_down.unwrap_or(match operation {
                Operation::Drill { .. } | Operation::Grid { .. } | Operation::M4 { .. } => {
                    kerfplot_core::default_pitch()
                }
                Operation::Face { .. } | Operation::Wasteboard { .. } | Operation::Slot { .. } => {
                    1.0
                }
            }),
            clearance: self.clearance,
            feed: self.feed.unwrap_or(feed),
            entry_feed: self.entry_feed.unwrap_or(entry),
            entry: match self.entry.as_str() {
                "plunge" => Entry::Plunge,
                "helix" => Entry::Helix,
                "ramp" => Entry::Ramp,
                _ => Entry::Auto,
            },
            plunge_capable: self.plunge_capable,
            plunge_feed: self.plunge_feed,
        }
    }
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Datum {
    Center,
    LowerLeft,
}
impl From<Datum> for Origin {
    fn from(value: Datum) -> Self {
        match value {
            Datum::Center => Self::Center,
            Datum::LowerLeft => Self::LowerLeft,
        }
    }
}

#[derive(Args)]
pub struct Area {
    #[command(flatten)]
    setup: Setup,
    #[arg(long)]
    origin: Datum,
    /// X dimension (mm).
    #[arg(long)]
    width: f64,
    /// Y dimension (mm).
    #[arg(long)]
    length: f64,
    /// Distance between adjacent passes (mm).
    #[arg(long, default_value = "1")]
    step_over: f64,
    /// Maximum descent per facing helix revolution (mm), independent of layer depth.
    #[arg(long,default_value_t=kerfplot_core::default_pitch())]
    helix_pitch: f64,
}

#[derive(Clone, Copy, ValueEnum)]
pub enum Direction {
    Horizontal,
    Vertical,
}

#[derive(Subcommand)]
pub enum Cut {
    /// Surface a rectangle.
    Face(Area),
    /// Surface a measured wasteboard.
    Wasteboard(Area),
    /// Bore a single hole at the work origin.
    Drill {
        #[command(flatten)]
        setup: Setup,
        /// Hole diameter (mm).
        #[arg(long)]
        diameter: f64,
        /// Maximum radial increment after the first bore (mm, default half the tool diameter).
        #[arg(long)]
        step_over: Option<f64>,
    },
    /// Bore a 4.75 mm shaft hole and a flat-bottomed head recess at the origin.
    M4 {
        #[command(flatten)]
        setup: Setup,
        /// Head recess diameter (mm).
        #[arg(long, default_value = "8")]
        diameter: f64,
        /// Maximum radial increment after the first bore (mm, default half the tool diameter).
        #[arg(long)]
        step_over: Option<f64>,
        /// Recess depth from the surface (mm).
        #[arg(long)]
        countersink_depth: f64,
    },
    /// Cut a straight slot.
    Slot {
        #[command(flatten)]
        setup: Setup,
        #[arg(long)]
        origin: Datum,
        /// Tool center travel (mm).
        #[arg(long)]
        length: f64,
        #[arg(long, default_value = "horizontal")]
        axis: Direction,
    },
    /// Bore a rectangular array of holes.
    Grid {
        #[command(flatten)]
        setup: Setup,
        /// Center of the array or center of the lower-left hole.
        #[arg(long)]
        origin: Datum,
        #[arg(long)]
        diameter: f64,
        /// Maximum radial increment after the first bore (mm, default half the tool diameter).
        #[arg(long)]
        step_over: Option<f64>,
        #[arg(long)]
        columns: u32,
        #[arg(long)]
        rows: u32,
        /// Column spacing (mm).
        #[arg(long)]
        pitch_x: f64,
        /// Row spacing (mm).
        #[arg(long)]
        pitch_y: f64,
    },
}

impl Cut {
    pub fn job(self) -> Job {
        match self {
            Self::Face(Area {
                setup,
                origin,
                width,
                length,
                step_over,
                helix_pitch,
            }) => setup.resolve(
                origin.into(),
                Operation::Face {
                    width,
                    length,
                    step_over,
                    helix_pitch,
                },
            ),
            Self::Wasteboard(Area {
                setup,
                origin,
                width,
                length,
                step_over,
                helix_pitch,
            }) => setup.resolve(
                origin.into(),
                Operation::Wasteboard {
                    width,
                    length,
                    step_over,
                    helix_pitch,
                },
            ),
            Self::Drill {
                setup,
                diameter,
                step_over,
            } => setup.resolve(
                Origin::Center,
                Operation::Drill {
                    diameter,
                    step_over,
                },
            ),
            Self::M4 {
                setup,
                diameter,
                step_over,
                countersink_depth,
            } => setup.resolve(
                Origin::Center,
                Operation::M4 {
                    diameter,
                    step_over,
                    countersink_depth,
                },
            ),
            Self::Slot {
                setup,
                origin,
                length,
                axis,
            } => setup.resolve(
                origin.into(),
                Operation::Slot {
                    length,
                    axis: match axis {
                        Direction::Horizontal => Axis::Horizontal,
                        Direction::Vertical => Axis::Vertical,
                    },
                },
            ),
            Self::Grid {
                setup,
                origin,
                diameter,
                step_over,
                columns,
                rows,
                pitch_x,
                pitch_y,
            } => setup.resolve(
                origin.into(),
                Operation::Grid {
                    diameter,
                    step_over,
                    columns,
                    rows,
                    pitch_x,
                    pitch_y,
                },
            ),
        }
    }
}
