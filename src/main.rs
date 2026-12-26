use std::collections::HashMap;
use std::env;
use std::fs::File;
use std::io::Read;
use std::time::Instant;

fn analyze_txt(text: String) {
    let mut char_occurrences: HashMap<char, u32> = HashMap::new();
    let mut word_occurrences: HashMap<String, u32> = HashMap::new();

    for line in text.lines() {
        find_char_occ_in_line(&mut char_occurrences, line);
        find_word_occ_in_line(&mut word_occurrences, line);
    }
    println!("{:?}", char_occurrences);
    println!("{:?}", word_occurrences);
}

fn find_word_occ_in_line(word_map: &mut HashMap<String, u32>, line: & str) {
    for word in line.split(" ") {
        let word = String::from(word).to_lowercase();
        let count: &u32 = word_map.get(&word).unwrap_or_else(|| &0);
        word_map.insert(word, count + 1);
    }
}

fn find_char_occ_in_line(char_map: &mut HashMap<char, u32>, line: &str) {
    for mut char in line.chars() {
        char.make_ascii_uppercase();
        let count: &u32 = char_map.get(&char).unwrap_or_else(|| &0);
        char_map.insert(char, count + 1);
    }
}

fn get_contents_from_filepath(filepath: String) -> String {
    let file_result = File::open(filepath);
    let mut contents = String::new();

    let mut file = match file_result {
        Ok(file_result) => file_result,
        Err(error) => panic!("Cannot open file {error:?}"),
    };
    file.read_to_string(&mut contents)
        .expect("Cannot read provided file");
    contents
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut filepath = String::new();
    for (i, arg) in args.iter().enumerate() {
        match arg.as_str() {
            "-f" => filepath = String::from(&args[i + 1]),
            s if s.starts_with("-") => println!("unsuported operation: {}", arg),
            _ => {}
        }
    }

    let contents = get_contents_from_filepath(filepath);
    let start_time = Instant::now();
    analyze_txt(contents);

    println!("{:?}", start_time.elapsed())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn give_when_then() {

    }
}