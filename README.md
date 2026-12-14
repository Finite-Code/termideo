# termideo
ASCII Video, now over the terminal with Image Support

<img width="1257" height="842" alt="image" src="https://github.com/user-attachments/assets/8e084122-13d3-4a75-b17f-91bb587f2428" />



https://github.com/user-attachments/assets/0faf5e77-999d-4874-aba3-37715fbb43a5



termideo is a terminal-based video player that supports viewing videos in ASCII format. It is different from the the traditional terminal video players that utilize Unicode characters to display frames.

termideo uses ASCII characters to ensure broad compatibility across various terminal clients, specially those that might not support unicode.

This project was written by me in Rust. Initially as I planned it to be a Cyberpunk-themed video player that lives in the terminal. It has since turned into a more general purpose media player.

> A small note to myself: Might look into adding color support later, rn it's purely monochrome. Make an issue about it if you want to see color in the future xD

## Downloads
<i>The Downloads for the project are available on the [Releases](https://github.com/Finite-Code/termideo/releases) page. </i> You can also build the project from source by following the instructions below.


## Building from Source

<b>To build: </b>
> Building termideo from source requires you to have Rust installed on your system. Do so by following the instructions from the [official Rust website](https://www.rust-lang.org/tools/install).

<b>1. Clone the repository: </b>
   ```bash
   git clone https://github.com/Finite-Code/termideo.git
   ```

<b>2. Navigate to the project folder: </b>
   ```bash
   cd /path/to/termideo
   ```

**3. Build it!**

```bash
cargo build --release
```

> **Tip:** You can omit the `--release` flag if you want to build in debug mode to debug or help with the code. Note that debug builds can be slower, although the project is notably quick to compile due to its small size.


<b>4. Run it! </b>
   ```bash
   cargo run --release
   ```
   > To pass arguements like path to a file or help. Use `cargo run --release -- <whatever arguement>`

## Usage
```bash
./termideo <here goes path to any file!>
```

or simply:

```bash
./termideo
```


## Requirements
- Rust (for building from source)
- ffmpeg for video decoding. install it for your system using a appropriate guide from the internet. 

## AI DISCLOSURE
LLMs were used to:
- brainstorm the initial loop system since I had no clue how to repeat a frame over and over.
- fix bugs, 2-3 times. (forgot exact cases but it was related to the video system).
- to generate release binaries using Github actions for all types of machines. (I only have a mac)
