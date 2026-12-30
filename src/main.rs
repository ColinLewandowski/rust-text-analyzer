use std::collections::HashMap;
use std::{env, f64};
use std::time::Instant;
use text_analyzer::analyze_text::analyze_text;
use text_analyzer::get_contents_from_filepath;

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

    let contents = &get_contents_from_filepath(filepath);
    let start_time = Instant::now();
    let (char_occurrences, word_occurrences) = analyze_text(contents, show_punctuation);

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