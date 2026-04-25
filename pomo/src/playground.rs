use std::io::{self, Write};
use std::thread;
use std::time::{Duration,SystemTime};


fn smthing(start: SystemTime, duration_min: u64) -> String{
    let left = duration_min * 60 - SystemTime::now().duration_since(start).unwrap().as_secs();
    let min = (left/60);
    let sec = (left%60);
    return format!("{:02}:{:02}", min, sec);
}

fn main() {
    let now = SystemTime::now();
    let alarm_deadline = now + Duration::from_mins(10);
    loop{
        println!("{}", smthing(now, 10));

        thread::sleep(Duration::new(1,0));
    }
    
}