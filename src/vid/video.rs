use opencv::videoio;
use opencv::prelude::*;
use opencv::imgproc;
use opencv::core::Size;

// use crossterm;
// use crossterm::{execute, cursor::MoveTo};

use std::io::stdout;
use std::io::Write;
use std::{thread, time::Duration};

pub fn video(v_path: &str, terminal: &mut crate::ui::AppTerminal) -> Result<(), Box<dyn std::error::Error>> {

    // let v_path = "vid/bad.mp4"; // hardcoded bad apple video not needed anymore!
    let density = " .,:;i1tfLCG08#@";
    let chars: Vec<char> = density.chars().collect();

    let mut mat = Mat::default();
    let mut remat = Mat::default(); // another container!
    let mut vid = videoio::VideoCapture::from_file(v_path, videoio::CAP_ANY)?;
    let mut _framebuffer = String::new();

    if !vid.is_opened()?{
        return Err(format!("Couldn't open the file!: {}", v_path).into());
    }

    let fps = vid.get(videoio::CAP_PROP_FPS)?;
    let _frametime = (1000.0/fps) as u64;

    let tgt_f_time = Duration::from_millis((1000.0/fps) as u64);

    println!("Starting video processing...");

    loop {
        let start = std::time::Instant::now();

        let (term_w, term_h) = crate::ui::viewport_size(terminal)?; // Keep checking the size, now with the new ui

        let success = vid.read(&mut mat)?;

        if !success {
            println!("Video Ended!");
            break;
        }

        imgproc::resize(
            &mat, &mut remat,
            Size::new(term_w as i32, term_h as i32),
            0.0, 0.0,
            imgproc::INTER_AREA
        )?;

        let wdh = remat.cols(); // define width
        let hgh = remat.rows(); //  and   height

        // execute!(stdout(), MoveTo(0,0))?;

        let mut framebuffer = String::new();


        for y in 0..hgh{ // DON'T stepby(2) anymore cuz imgproc's got it
            for x in 0..wdh{

                let pix = remat.at_2d::<opencv::core::Vec3b>(y, x)?;

                let b = pix[0] as f32;
                let g = pix[1] as f32;
                let r = pix[2] as f32;

                // Internet formula: high green cause we are sensitive to it
                // Also: opencv uses BGR
                let mut luma = (b*0.0722) + (g*0.7152) + (r*0.2126);

                if luma < 15.0 {luma=0.00;}
                if luma >240.0 {luma=255.0;}

                let index = ((luma/255.0) * (chars.len() - 1) as f32) as usize;

                let ascii_char = chars[index];
                framebuffer.push(ascii_char);
            }
            framebuffer.push('\n');
        }

        crate::ui::render_frame(terminal, v_path, &framebuffer, "ctrl+C: Quit")?;

        // println!("{}", framebuffer);
        stdout().flush()?;

        if let Some(remaining) = tgt_f_time.checked_sub(start.elapsed()){
            thread::sleep(remaining);
        }
    }

    Ok(())
}