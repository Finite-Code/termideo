use std::io;
use crossterm::{cursor::{MoveToNextLine, Show, MoveTo}, execute, terminal::{Clear, ClearType, EnterAlternateScreen}};
use std::io::{stdout, Write};
use std::path::Path;
use std::env;

// the modularized components
pub mod vid;
pub mod img;
pub mod ui;
use crate::img::image::image;
use crate::vid::video::video;

// ratatui stuff, hehe
use ratatui::{
    style::{Color, Style},
    layout::{Constraint, Direction, Layout},
    widgets::{Block, BorderType, Borders, Paragraph},
    backend::CrosstermBackend,
    Terminal,
};

fn main() {
    letme_exit();

    let args: Vec<String> = env::args().collect();
    let mut path = String::new();

    if args.len() > 1{
        let arg = &args[1];

        path = args[1].clone();

        if arg=="-h" || arg == "--help" || arg == "help"{
            help();
            return();
        }
    } else {
        println!("You sir, didn't submit a path, paste one in, or press Ctrl+C to exit.");
        io::stdin()
            .read_line(&mut path)
            .expect("Failed to read a path!");
    }

    let path = path.trim();

    let ext = Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_lowercase());

    execute!(stdout(), EnterAlternateScreen).expect("Alt screen failed");
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))
        .expect("terminal also failed man :(");

    Clear(ClearType::All);
    MoveTo(0,0);

    let _ = terminal.clear();

    match ext.as_deref() {
        Some("mp4" | "mov" | "gif" ) => {
            println!("Video playback initialized"); // this is allowed because video will wipe the terminal clean

            if let Err(e) = video(path, &mut terminal){
                println!("Oops! Something has went wrong. Details here: {}", e)
            }
        }

        Some("png" | "jpg" | "jpeg" | "tiff" | "bpm" | "ico" | "avif") => {
            println!("Video playback initialized"); // won't clutter the terminal with such text.

            if let Err(e) = image(path, &mut terminal){
                println!("Oops! Something has went wrong. Details here: {}", e)
            }
        }

        _ => { // this underscore handles the edge cases
            println!("something's not right... check the supported formats, path");
        }
    }
}

fn help(){
    println!("Termideo: ASCII Video, now over the terminal with Image Support!");
    // println!("          with GPU acceleration support for video."); some day
    println!("USAGE: ");
    println!("      termideo <PATH>         Displays any supported image or video file.");
    println!("      termideo -h, --help     Show this message");
    println!("SUPPORTED FORMATS: ");
    println!("      Image: .png .jpg .jpeg .tiff .bmp .ico .avif");
    println!("      Video: .mp4 .mov .gif")
}

fn letme_exit() {
    ctrlc::set_handler(move || {
            // display cursor before we leave
            let _ = execute!(stdout(), MoveToNextLine(1), Clear(ClearType::CurrentLine), Show);

            println!("Performing a clean exit...");
            let _ = stdout().flush();

            std::process::exit(0);
        }).expect("Error exiting cleanly!");
}