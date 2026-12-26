// naTERMity - an animated nativity terminal screensaver
// Copyright (C) 2024-2026 Benjamin S Osenbach
//
// Inspired by ChristBASHTree (https://github.com/sergiolepore/ChristBASHTree)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use clap::Parser;
#[derive(Parser, Debug)]
#[command(author = "Benjamin S Osenbach", version = "2.0.0", about = "An animated nativity terminal screensaver", long_about = None)]
struct Args {
    /// Christmas in July mode
    #[arg(short, long)]
    july: bool,

    /// Orthodox Christmas mode
    #[arg(short, long)]
    orthodox: bool,
}

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{poll, read, Event, KeyEventKind};
use crossterm::style::Stylize;
use crossterm::style::{Color, PrintStyledContent};
use crossterm::terminal::{size, Clear, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::{execute, queue, terminal};

use fastrand;
use jiff::{civil::date, SignedDuration, Timestamp, ZonedDateTime};
use std::{io, io::stdout, thread, time};

const BROWN: Color = Color::Rgb {
    r: 139,
    g: 69,
    b: 19,
};
const PURPLE: Color = Color::Rgb {
    r: 159,
    g: 43,
    b: 154,
};
const ORANGE: Color = Color::Rgb {
    r: 255,
    g: 87,
    b: 51,
};

fn main() {
    let mut stdout = stdout();
    terminal::enable_raw_mode().unwrap();
    execute!(stdout, EnterAlternateScreen, Hide).unwrap();

    let args = Args::parse();

    let noel_month: u32 = if args.july {
        7
    } else if args.orthodox {
        1
    } else {
        12
    };

    //outer loop runs every 5 min to update the scene
    'outer: loop {
        let today = ZonedDateTime::now();
        let five_min_later = Timestamp::now()
            .checked_add(SignedDuration::new(5 * 60, 0))
            .unwrap();
        let tz = today.time_zone().iana_name().ok_or("Etc/GMT").unwrap();

        let christmas = match noel_month {
            //orthodox Christmas looks forward to next year from December
            //I made a determination that Christmas Eve starts at 7pm (19:00)
            1 if today.month() == 12 => date(today.year() + 1, 1, 6).at(19, 0, 0, 0).in_tz(tz),
            1 => date(today.year(), 1, 6).at(19, 0, 0, 0).in_tz(tz),
            7 => date(today.year(), 7, 25).at(19, 0, 0, 0).in_tz(tz),
            _ => date(today.year(), 12, 25).at(19, 0, 0, 0).in_tz(tz),
        }
        .unwrap();

        let span = today.until((jiff::Unit::Day, &christmas)).unwrap();
        let days_till_christmas = span.get_days();

        let scene = match days_till_christmas {
            //Christmas season .. Christmas Adam
            2..24 => 1,
            //Christmas Eve to 12 days of Christmas
            -11..=1 => 2,
            //Epiphany to Candlemas
            -40..=-12 => 3,
            //Out of season
            _ => 0,
        };

        let (term_w, term_h) = size().unwrap();

        print_scene(scene, term_w, term_h);
        if term_h < 16 {
            panic!("The terminal height is too short for the scene");
        }
        let width = term_w as usize;

        //create a vector of u16's representing the star's position
        //generating (0,0) will throw an error: Goto is one-based
        let num_stars = width;
        let num_cells = (5 * width) as u16;

        let mut star_positions: Vec<u16> = vec![0u16; num_stars];
        star_positions.fill_with(|| fastrand::u16(0..num_cells));
        star_positions.sort_unstable();

        //print out the grey background stars
        for i in &star_positions {
            execute!(
                stdout,
                MoveTo(i % (width as u16), i / (width as u16)),
                PrintStyledContent(".".grey())
            )
            .unwrap();
        }

        let mut last_pos: u16 = 0;

        //inner loop runs every second to twinkle stars
        loop {
            if poll(std::time::Duration::from_millis(200)).unwrap() {
                match read().unwrap() {
                    Event::Key(event) => {
                        //quit nicely on keypress
                        if event.kind == KeyEventKind::Press {
                            execute!(stdout, Show, LeaveAlternateScreen).unwrap();
                            terminal::disable_raw_mode().unwrap();
                            std::process::exit(0)
                        }
                    }
                    Event::Resize(new_w, new_h) => print_scene(scene, new_w, new_h),
                    _ => {}
                }
            }

            execute!(
                stdout,
                MoveTo(last_pos % (width as u16), last_pos / (width as u16)),
                PrintStyledContent(".".grey())
            )
            .unwrap();

            //blank out 1/3 of the stars
            for i in fastrand::choose_multiple(&star_positions, num_stars / 3) {
                execute!(
                    stdout,
                    MoveTo(i % (width as u16), i / (width as u16)),
                    PrintStyledContent(" ".grey())
                )
                .unwrap();
            }

            //reveal 1/3 of the stars
            for i in fastrand::choose_multiple(&star_positions, num_stars / 3) {
                execute!(
                    stdout,
                    MoveTo(i % (width as u16), i / (width as u16)),
                    PrintStyledContent(".".grey())
                )
                .unwrap();
            }

            //set up one traveling star (*)
            if let Some(pos) = fastrand::choice(&star_positions) {
                execute!(
                    stdout,
                    MoveTo(pos % (width as u16), pos / (width as u16)),
                    PrintStyledContent("*".white())
                )
                .unwrap();

                //mark this to be reset on the next run
                last_pos = *pos;
            }

            print_star(scene, term_w).unwrap();

            let ray_round = Timestamp::now().as_second() % 5;
            if scene > 1 {
                print_rays(term_w, ray_round as u16);
            }
            thread::sleep(time::Duration::from_millis(400));

            //update the scene every 5 minutes
            if Timestamp::now() >= five_min_later {
                continue 'outer;
            }
        }
    }
}

fn print_scene(scene: u32, term_w: u16, term_h: u16) {
    let mut stdout = stdout();

    //clear the screen on each iteration
    execute!(stdout, Clear(terminal::ClearType::All)).unwrap();

    print_stable_manger(term_w, term_h).unwrap();

    match scene {
        0 => {}
        1 => {
            print_mary_joseph(term_w, term_h).unwrap();
        }
        2 => {
            print_mary_joseph(term_w, term_h).unwrap();
            print_jesus(term_w, term_h).unwrap();
        }
        _ => {
            print_mary_joseph(term_w, term_h).unwrap();
            print_jesus(term_w, term_h).unwrap();
            print_magi(term_w, term_h).unwrap();
        }
    }
}

fn print_stable_manger(width: u16, height: u16) -> io::Result<()> {
    let mut stdout = stdout();
    queue!(
        stdout,
        MoveTo(width / 2 - 2, height - 11),
        PrintStyledContent("./^\\.".with(BROWN))
    )?;

    for i in 1..5 {
        //stable roof
        queue!(
            stdout,
            MoveTo(width / 2 - 2 - 3 * i, height - 11 + i),
            PrintStyledContent(".%%.".with(BROWN)),
            MoveTo(width / 2 - 1 + 3 * i, height - 11 + i),
            PrintStyledContent(".%%.".with(BROWN))
        )?;
    }

    for j in 1..7 {
        //stable walls
        queue!(
            stdout,
            MoveTo(width / 2 - 13, height - 7 + j),
            PrintStyledContent("##".with(BROWN)),
            MoveTo(width / 2 + 12, height - 7 + j),
            PrintStyledContent("##".with(BROWN))
        )?;
    }

    //print manger
    queue!(
        stdout,
        MoveTo(width / 2 - 2, height - 2),
        PrintStyledContent(r#"""""""#.yellow()),
        MoveTo(width / 2 - 3, height - 1),
        PrintStyledContent(r#"/ \ / \"#.with(BROWN))
    )
}

fn print_star(scene: u32, width: u16) -> io::Result<()> {
    let mut stdout = stdout();
    match scene {
        0 => {
            execute!(
                stdout,
                MoveTo(width / 2 + 2, 1),
                PrintStyledContent("*".yellow().bold()),
                MoveTo(width / 2, 2),
                PrintStyledContent("*".yellow().bold()),
                MoveTo(width / 2 - 2, 3),
                PrintStyledContent("*".yellow().bold())
            )
        }
        1 => {
            execute!(
                stdout,
                MoveTo(width / 2, 1),
                PrintStyledContent(".".yellow().bold()),
                MoveTo(width / 2 - 2, 2),
                PrintStyledContent(". * .".yellow().bold()),
                MoveTo(width / 2, 3),
                PrintStyledContent(".".yellow().bold())
            )
        }
        _ => {
            execute!(
                stdout,
                MoveTo(width / 2, 1),
                PrintStyledContent(":".yellow().bold()),
                MoveTo(width / 2 - 3, 2),
                PrintStyledContent(".. * ..".yellow().bold()),
                MoveTo(width / 2, 3),
                PrintStyledContent(":".yellow().bold())
            )
        }
    }
}

fn print_mary_joseph(width: u16, height: u16) -> io::Result<()> {
    let mut stdout = stdout();

    //print Mary
    queue!(
        stdout,
        MoveTo(width / 2 - 6, height - 4),
        PrintStyledContent(".@".blue()),
        MoveTo(width / 2 - 6, height - 3),
        PrintStyledContent("%%#".blue()),
        MoveTo(width / 2 - 6, height - 2),
        PrintStyledContent("%%".blue()),
        MoveTo(width / 2 - 7, height - 1),
        PrintStyledContent("%%%".blue())
    )?;

    queue!(
        stdout,
        // Joseph's staff
        MoveTo(width / 2 + 5, height - 5),
        PrintStyledContent("?".with(BROWN)),
        MoveTo(width / 2 + 5, height - 4),
        PrintStyledContent("|".with(BROWN)),
        MoveTo(width / 2 + 5, height - 3),
        PrintStyledContent("|".with(BROWN)),
        MoveTo(width / 2 + 5, height - 2),
        PrintStyledContent("|".with(BROWN)),
        MoveTo(width / 2 + 5, height - 1),
        PrintStyledContent("|".with(BROWN)),
        // Joseph's body
        MoveTo(width / 2 + 7, height - 5),
        PrintStyledContent("@".green()),
        MoveTo(width / 2 + 6, height - 4),
        PrintStyledContent("#%".green()),
        MoveTo(width / 2 + 7, height - 3),
        PrintStyledContent("%%%".green()),
        MoveTo(width / 2 + 7, height - 2),
        PrintStyledContent("%%%".green()),
        MoveTo(width / 2 + 8, height - 1),
        PrintStyledContent("%%%".green())
    )
}

fn print_jesus(width: u16, height: u16) -> io::Result<()> {
    let mut stdout = stdout();

    queue!(
        stdout,
        MoveTo(width / 2 - 2, height - 3),
        PrintStyledContent("@##".white())
    )
}

fn print_magi(width: u16, height: u16) -> io::Result<()> {
    let mut stdout = stdout();

    //print Magi
    queue!(
        stdout,
        //magi 1
        MoveTo(width / 2 + 18, height - 6),
        PrintStyledContent("_     _     _".yellow()),
        MoveTo(width / 2 + 33, height - 6),
        PrintStyledContent("@   %".with(BROWN)),
        MoveTo(width / 2 + 18, height - 5),
        PrintStyledContent("@".red()),
        MoveTo(width / 2 + 24, height - 5),
        PrintStyledContent("@".with(PURPLE)),
        MoveTo(width / 2 + 30, height - 5),
        PrintStyledContent("@".with(ORANGE)),
        MoveTo(width / 2 + 34, height - 5),
        PrintStyledContent("#%%%%%%".with(BROWN)),
        MoveTo(width / 2 + 16, height - 4),
        PrintStyledContent("#".yellow()),
        MoveTo(width / 2 + 18, height - 4),
        PrintStyledContent("%%\\".red()),
        MoveTo(width / 2 + 22, height - 4),
        PrintStyledContent("^".green()),
        MoveTo(width / 2 + 34, height - 4),
        PrintStyledContent("#%%%%%%".with(BROWN)),
        MoveTo(width / 2 + 16, height - 4),
        PrintStyledContent("#".yellow()),
        MoveTo(width / 2 + 18, height - 4),
        PrintStyledContent("%%\\".red()),
        MoveTo(width / 2 + 24, height - 4),
        PrintStyledContent("%%\\ o".with(PURPLE)),
        MoveTo(width / 2 + 30, height - 4),
        PrintStyledContent("%%\\".with(ORANGE)),
        MoveTo(width / 2 + 35, height - 4),
        PrintStyledContent("%%%%%%%%".with(BROWN)),
        MoveTo(width / 2 + 16, height - 3),
        PrintStyledContent("#".yellow()),
        MoveTo(width / 2 + 17, height - 3),
        PrintStyledContent("#%%%".red()),
        MoveTo(width / 2 + 22, height - 3),
        PrintStyledContent("#".green()),
        MoveTo(width / 2 + 23, height - 3),
        PrintStyledContent("#%%%".with(PURPLE)),
        MoveTo(width / 2 + 28, height - 3),
        PrintStyledContent("#".with(PURPLE)),
        MoveTo(width / 2 + 29, height - 3),
        PrintStyledContent("#%%%".with(ORANGE)),
        MoveTo(width / 2 + 35, height - 3),
        PrintStyledContent("#%%%%=".with(BROWN)),
        MoveTo(width / 2 + 18, height - 2),
        PrintStyledContent("%%%".red()),
        MoveTo(width / 2 + 24, height - 2),
        PrintStyledContent("%%%".with(PURPLE)),
        MoveTo(width / 2 + 30, height - 2),
        PrintStyledContent("%%%".with(ORANGE)),
        MoveTo(width / 2 + 35, height - 2),
        PrintStyledContent("=    =".with(BROWN)),
        MoveTo(width / 2 + 18, height - 1),
        PrintStyledContent("%%%".red()),
        MoveTo(width / 2 + 24, height - 1),
        PrintStyledContent("%%%".with(PURPLE)),
        MoveTo(width / 2 + 30, height - 1),
        PrintStyledContent("%%%".with(ORANGE)),
        MoveTo(width / 2 + 34, height - 1),
        PrintStyledContent(".=   .=".with(BROWN)),
    )
}

fn print_rays(width: u16, round: u16) {
    let mut stdout = stdout();

    match round {
        //clear the rays
        0 => execute!(
            stdout,
            MoveTo(1, 6),
            Clear(terminal::ClearType::CurrentLine),
            MoveTo(1, 7),
            Clear(terminal::ClearType::CurrentLine),
            MoveTo(1, 8),
            Clear(terminal::ClearType::CurrentLine),
            MoveTo(1, 9),
            Clear(terminal::ClearType::CurrentLine),
        )
        .unwrap(),
        _ => execute!(
            stdout,
            MoveTo(width / 2 - 3 - 2 * round, 5 + round),
            PrintStyledContent("⟋".yellow()),
            MoveTo(width / 2 - 1 - round, 5 + round),
            PrintStyledContent("/".yellow()),
            MoveTo(width / 2, 5 + round),
            PrintStyledContent("|".yellow()),
            MoveTo(width / 2 + 1 + round, 5 + round),
            PrintStyledContent("\\".yellow()),
            MoveTo(width / 2 + 3 + 2 * round, 5 + round),
            PrintStyledContent("⟍".yellow())
        )
        .unwrap(),
    }
}
