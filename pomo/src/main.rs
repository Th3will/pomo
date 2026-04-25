// import clock
use std::time::{Duration, SystemTime};
use std::thread::sleep;
use std::io::Write; // for flushing stdout
mod audio;


const CLEAR_LINE: &str = "\x1b[2K";
const CURSOR_HOME: &str = "\r";
const CURSOR_UP: &str = "\x1b[1A";
// const CURSOR_DOWN: &str = "\x1b[1B";

macro_rules! print_flush {
    // ($($arg:tt)*) currently magic to me, supposedly tt stands for token tree, and the $() means to repeat the pattern inside for each argument passed in
    ($($arg:tt)*) => {{
        use std::io::{self, Write};
        // 1. Pass the arguments into the standard print! macro
        print!($($arg)*);
        // 2. Immediately flush stdout
        io::stdout().flush().unwrap();
    }};
}

macro_rules! update_line {
    ($($arg:tt)*) => {{
        print_flush!("{}{}{}", $crate::CURSOR_HOME, $crate::CLEAR_LINE, format!($($arg)*));
    }};
}

// string_from_time left
fn time_left_str(start: SystemTime, duration_min: u64) -> String{
    let left = duration_min * 60 - SystemTime::now().duration_since(start).unwrap().as_secs();
    let min = (left/60);
    let sec = (left%60);
    return format!("{:02}:{:02}", min, sec);
}

fn main() {
    //print clock time 
    
    let mut phase = "productive";
    let mut index = 0;
    
    let productive_time = [1, 2, 25, 25];
    let break_time = [1, 3, 5, 35];

    loop{ //infinite loop
        // timer start
        let start = SystemTime::now();
        let timer_duration = if phase == "productive" { productive_time[index/2] } else { break_time[index/2] };
        let alarm_deadline = start + Duration::from_mins(timer_duration);

        // calculate the system time after timer_duration, sleep 1 second until the time is reached, updating the line with the duration left.
        while (alarm_deadline > SystemTime::now()){
            update_line!("{} timer: {}", phase, time_left_str(start, timer_duration));
            sleep(Duration::from_secs(1)); // simulate work for 25 seconds
        }
        // figure out some way of updating the timer to print out in real time

        // timer end
        // figure out how to play a sound when the timer is up  
        audio::play_chime();
        update_line!("timer done please press enter to start next phase");
        // wait for an input to start the next timer
        std::io::stdin().read_line(&mut String::new()).unwrap();
        
        //read_line expects an enter so we get a new line, need to 
        print!("{}", CURSOR_UP);
        print!("{}", CLEAR_LINE);

        // next phase logic
        phase = if phase == "productive" { "break" } else { "productive" };
        index = (index + 1) % 8;
    }

}
    