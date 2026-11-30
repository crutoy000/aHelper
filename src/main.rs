use clap::{Parser, Subcommand, ValueEnum};
use std::fs;
#[derive(Parser)]
#[command(name = "aHelper", version, about = "Asus Tuf Gaming A15 FA506NCG Control Utility")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Get device state
    Get {
        #[arg(value_enum)]
        target: Target,
    },
    /// Set device state
    Set {
        #[arg(value_enum)]
        target: Target,

        value: i32,
    },
    /// Set Profile
    Profile {
        #[arg(value_enum)]
        profile: Profile,
    }
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
enum Profile {
    BestPerfomance,
    Balanced,
    PowerSave,
}

#[derive(Copy, Clone, PartialEq, Eq, ValueEnum)]
enum Target {
    Fppt,
    Sppt,
    Spl,
    Thrtlpolicy,
    TurboBoost,
    Dgpu,
    Nvboost,
    Panelod,
}

fn main() {
    let cli = Cli::parse();
    
    let dgpu = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/dgpu_disable").unwrap();
    let ppt_fppt = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/ppt_fppt").unwrap();
    let ppt_pl1_spl = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/ppt_pl1_spl").unwrap();
    let ppt_pl2_sppt = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/ppt_pl2_sppt").unwrap();
    let nv_dynamic_boost = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/nv_dynamic_boost").unwrap();
    let panel_od = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/panel_od").unwrap();
    let throttle_thermal_policy = fs::read_to_string("/sys/devices/platform/asus-nb-wmi/throttle_thermal_policy").unwrap();
    let turbo_boost = fs::read_to_string("/sys/devices/system/cpu/cpufreq/boost").unwrap();

    match cli.command {
        Commands::Get { target } => match target {
            Target::Dgpu => println!("Disable dgpu is {}", dgpu),
            Target::Fppt => println!("{}W", ppt_fppt.trim()),
            Target::Sppt => println!("{}W", ppt_pl2_sppt.trim()),
            Target::Spl => println!("{}W", ppt_pl1_spl.trim()),
            Target::TurboBoost => println!("{}", turbo_boost.trim()),
            Target::Thrtlpolicy => println!("{}", throttle_thermal_policy.trim()),
            Target::Nvboost => println!("{}W", nv_dynamic_boost.trim()),
            Target::Panelod => println!("{}", panel_od.trim()),

        },
        Commands::Set { target, value } => match target {
            Target::Fppt => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_fppt", value.to_string())
                    .expect("Failed to write to file");
            }

            Target::Sppt => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl2_sppt", value.to_string())
                    .expect("Failed to write to file");
            }

            Target::Spl => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl1_spl", value.to_string())
                    .expect("Failed to write to file")
            }

            Target::TurboBoost => {
                fs::write("/sys/devices/system/cpu/cpufreq/boost", value.to_string())
                    .expect("Failed to write to file")
            }

            Target::Thrtlpolicy => {
                fs::write("/sys/devices/platform/asus-nb-wmi/throttle_thermal_policy", value.to_string())
                    .expect("Failed to write to file")
            }

            Target::Dgpu => {
                fs::write("/sys/devices/platform/asus-nb-wmi/dgpu_disable", value.to_string())
                    .expect("Failed to write to file")
            }

            Target::Nvboost => {
                fs::write("/sys/devices/platform/asus-nb-wmi/nv_dynamic_boost", value.to_string())
                    .expect("Failed to write to file")
            }

            Target::Panelod => {
                fs::write("/sys/devices/platform/asus-nb-wmi/panel_od", value.to_string())
                    .expect("Failed to write to file")
            }


        },
        Commands::Profile { profile } => match profile {
            Profile::BestPerfomance => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_fppt", "40")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl1_spl", "40")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl2_sppt", "40")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/system/cpu/cpufreq/boost", "1")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/nv_dynamic_boost", "25")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/throttle_thermal_policy", "1")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/panel_od", "1")
                    .expect("Failed to write to file");
            }
            Profile::Balanced => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_fppt", "15")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl1_spl", "15")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl2_sppt", "15")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/system/cpu/cpufreq/boost", "1")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/nv_dynamic_boost", "5")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/throttle_thermal_policy", "0")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/panel_od", "1")
                    .expect("Failed to write to file");
            }
            Profile::PowerSave => {
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_fppt", "5")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl1_spl", "5")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/ppt_pl2_sppt", "5")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/system/cpu/cpufreq/boost","0")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/nv_dynamic_boost", "5")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/throttle_thermal_policy", "2")
                    .expect("Failed to write to file");
                fs::write("/sys/devices/platform/asus-nb-wmi/panel_od", "0")
                    .expect("Failed to write to file");
            }
        },
    }
}
