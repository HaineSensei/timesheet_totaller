use std::convert::TryInto;
use std::fmt::Display;
use std::io::{BufRead, BufReader};
use std::fs::File;
use std::env;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Time {
    hours: u8,
    minutes: u8
}

impl Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"{:02}:{:02}",self.hours,self.minutes)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StartEnd {
    Start,
    End
}
use StartEnd::*;

impl Time {
    fn new(val: &str) -> Result<Self,&'static str> {
        let [hours,minutes]: [&str;2] = match val.split(':').collect::<Vec<_>>().try_into() {
            Ok(x) => x,
            Err(_) => return Err("val didn't have exactly 1 colon."),
        };
        Ok(Time {
            hours: match hours.parse() {
                Ok(x) => x,
                Err(_) => return Err("Failed to parse hours component into u8")
            },
            minutes: match minutes.parse() {
                Ok(x) => x,
                Err(_) => return Err("Failed to parse minutes component into u8")
            },
        })
    }

    fn from_minutes(mins: usize) -> Self {
        Self {
            hours: (mins/60) as u8,
            minutes: (mins%60) as u8
        }
    }

    fn to_minutes(self, start_end: StartEnd) -> usize {
        match self {
            Time{hours:0, minutes:0} => match start_end {
                Start => 0,
                End => 60*24
            },
            Time{hours, minutes} => 60*(hours as usize) + (minutes as usize)
        }
    }
}

fn main() -> Result<(), &'static str> {
    let mut args = env::args();
    let filename = match args.len() {
        2 => args.nth(1).unwrap(),
        _ => return Err("Usage: timesheet_totaller <filename.csv>"),
    };
    let file = match File::open(filename) {
        Ok(x) => x,
        Err(_) => return Err("Failed to open file."),
    };
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    assert_eq!(
        lines
        .next().unwrap().unwrap(),
        "date, start, end"
        .to_string()
    );

    let mut total = 0;
    for line in lines {
        let [start, end] = match line {
            Ok(line) => match <Vec<&str> as TryInto<[&str;3]>>::try_into((&line).split(',').collect::<Vec<_>>())
            {
                Ok([_,start,end]) => [Time::new(start.trim())?, Time::new(end.trim())?],
                Err(_) => return Err("Failed to split line into 3 sections")
            },
            Err(_) => return Err("Failed to read line"),
        };
        total += end.to_minutes(End) - start.to_minutes(Start);
    }
    let total_time = Time::from_minutes(total);
    println!("Total time: {total_time}");
    Ok(())
}