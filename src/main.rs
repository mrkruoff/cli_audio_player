//use rodio;
use std::fs;
use std::io;
use std::io::BufReader;
use std::collections::HashMap;
use rodio::{Decoder, MixerDeviceSink, source::Source};

fn read_directory(path: String) -> HashMap<i32, String> {
    let paths = fs::read_dir(path).unwrap();
    let mut index = 1;
    let mut files = HashMap::new();
    for path in paths {
        files.insert(index,path.unwrap().file_name().into_string().unwrap());
        index += 1;
        // println!("{}", path.unwrap().file_name().into_string().unwrap());
    }
    let mut sorted: Vec<_> = files.iter().collect();
    sorted.sort_by_key( |x| (x.0, x.1));
    for (key, val) in sorted {
        println!("{}: {}", key, val);
    }
    files
}

fn main() {
    let dir = read_directory("./music".to_string());
    println!("Which file would you like to play?");
    let mut input_string = String::new();
    io::stdin().read_line(&mut input_string).expect("Failed to read line");
    let index: i32 = input_string.trim().parse().unwrap();
    println!("You chose {}",dir[&index]);
    let sink_handle = rodio::DeviceSinkBuilder::open_default_sink()
        .expect("open default audio stream");
    let full_path = format!("./music/{}", dir[&index]);
    let file = BufReader::new(fs::File::open(full_path).unwrap());
    let player = rodio::play(&sink_handle.mixer(),file).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1000000));
}
