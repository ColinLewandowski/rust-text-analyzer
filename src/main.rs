use std::collections::HashMap;
use std::{env, f64};
use std::fs::File;
use std::io::Read;
use std::time::Instant;

const PUNCTUATION: [char; 21] = ['(', ')', ',', '\"', '.', ';', ':', '\'', '-', '_', '?', '!', '|', '%', '@', '&', '*', '[', ']', '{', '}'];

fn analyze_txt(text: String, show_punctuation: bool) -> (HashMap<char, u32>, HashMap<String, u32>) {
    let mut char_occurrences: HashMap<char, u32> = HashMap::new();
    let mut word_occurrences: HashMap<String, u32> = HashMap::new();

    for line in text.lines() {
        find_char_occ_in_line(&mut char_occurrences, line, show_punctuation);
        find_word_occ_in_line(&mut word_occurrences, line);
    }

    (char_occurrences, word_occurrences)
}

fn find_word_occ_in_line(word_map: &mut HashMap<String, u32>, line: &str) {
    for word in line.split(" ") {
        let word = String::from(word).to_lowercase().replace(&PUNCTUATION[..], "");
        let count: &u32 = word_map.get(&word).unwrap_or_else(|| &0);
        word_map.insert(word, count + 1);
    }
}

fn find_char_occ_in_line(char_map: &mut HashMap<char, u32>, line: &str, show_punctuation: bool) {
    for mut char in line.chars() {
        if show_punctuation || !&PUNCTUATION.contains(&char) && char != ' ' {
            char.make_ascii_uppercase();
            let count: &u32 = char_map.get(&char).unwrap_or_else(|| &0);
            char_map.insert(char, count + 1);
        }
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
    let mut show_punctuation = false;
    for (i, arg) in args.iter().enumerate() {
        match arg.as_str() {
            "-f" => filepath = String::from(&args[i + 1]),
            "-sp" => show_punctuation = true,
            s if s.starts_with("-") => println!("unsuported operation: {}", arg),
            _ => {}
        }
    }

    let contents = get_contents_from_filepath(filepath);
    let start_time = Instant::now();
    let (char_occurrences, word_occurrences) = analyze_txt(contents, show_punctuation);

    show_char_occurrences_freq(&char_occurrences);
    println!();
    show_word_occurrences_freq(&word_occurrences);
    println!("Analysis completed in {:?}", start_time.elapsed());
}

fn show_word_occurrences_freq(occurrences: &HashMap<String, u32>) {
    let char_count_before_stats = 16;
    let total_count = occurrences.values().sum::<u32>();
    println!("##################################");
    println!("# WORD | OCCURENCES | FREQUENCES #");
    for (entry, value) in occurrences.iter() {
        println!("# {entry:char_count_before_stats$} | {occurrences} | {freq:.4}% #",
                 entry = entry,
                 occurrences = value,
                 freq = f64::from(100) * f64::from(*value) / f64::from(total_count));
    }
    println!("##################################");
    println!("# Number of words: {total_count}           #");
    println!("##################################");
}

fn show_char_occurrences_freq(occurrences: &HashMap<char, u32>) { //TODO fix formatting
    let char_count_before_freq = 8;
    let total_count = occurrences.values().sum::<u32>();
    println!("##################################");
    println!("# CHAR | OCCURENCES | FREQUENCES #");
    for (entry, value) in occurrences.iter() {
        println!("# {entry}    | {occurrences:char_count_before_freq$}   | {freq:.4}% #",
                 entry = entry,
                 occurrences = value,
                 freq = f64::from(100) * f64::from(*value) / f64::from(total_count));
    }
    println!("##################################");
    println!("# Number of chars: {total_count}          #");
    println!("##################################");
}


#[cfg(test)]
mod unit_tests {
    use super::*;
    #[test]
    fn given_empty_string_when_analyze_text_then_returns_empty_maps() {
        let empty_string = String::from("");

        let (chars, words) = analyze_txt(empty_string, false);

        assert_eq!(HashMap::new(), chars);
        assert_eq!(HashMap::new(), words)
    }

    #[test]
    fn given_no_punctuation_when_analyze_text_then_returns_no_punctuation_in_char_map() {
        let contents = String::from("!\"/$%?&*()'.:asbngfngf");

        let (chars, _words) = analyze_txt(contents, false);

        assert!(chars.iter().all(|(entry, _value)| !PUNCTUATION.contains(entry)));
    }

    #[test]
    fn given_show_punctuation_and_text_with_punctuation_when_analyze_text_then_returns_no_punctuation_in_char_map() {
        let contents = String::from("!\"/$%?&*()'.:asbngfngf");

        let (chars, _words) = analyze_txt(contents, true);

        assert!(chars.iter().any(|(entry, _value)| PUNCTUATION.contains(entry)));
    }
}

mod performance_test {
    use super::*;
}