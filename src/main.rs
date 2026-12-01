mod scaffold;

use std::{fs, panic};

use clap::{Parser, Subcommand};
use year2026::solutions::DAYS;

#[derive(Parser)]
#[command(args_conflicts_with_subcommands = true)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,

    day: Option<u8>,

    #[arg(short, long)]
    part: Option<u8>,
}

#[derive(Subcommand)]
enum Command {
    New { day: Option<u8> },
}

fn main() {
    let args = Args::parse();

    if let Some(Command::New { day }) = args.command {
        scaffold::new_day(day);
        return;
    }

    for (day, run) in DAYS {
        if args.day.is_some_and(|d| d != *day) {
            continue;
        }

        match fs::read_to_string(format!("inputs/day{day:02}.txt")) {
            Ok(data) => {
                let data = data.replace('\r', "");
                let _ = panic::catch_unwind(|| run(*day, data.trim_matches('\n'), args.part));
            }
            Err(_) => println!("No input for day {day}."),
        }
    }
}
