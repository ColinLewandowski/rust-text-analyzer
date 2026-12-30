use std::collections::HashMap;

    pub const PUNCTUATION: [char; 21] = ['(', ')', ',', '\"', '.', ';', ':', '\'', '-', '_', '?', '!', '|', '%', '@', '&', '*', '[', ']', '{', '}'];
    pub fn analyze_text(text: &String, show_punctuation: bool) -> (HashMap<char, u32>, HashMap<String, u32>) {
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



#[cfg(test)]
mod unit_tests {
    use std::collections::HashMap;
    use crate::analyze_text::{analyze_text, PUNCTUATION};

    #[test]
    fn given_empty_string_when_analyze_text_then_returns_empty_maps() {
        let empty_string = &String::from("");

        let (chars, words) = analyze_text(empty_string, false);

        assert_eq!(HashMap::new(), chars);
        assert_eq!(HashMap::new(), words)
    }

    #[test]
    fn given_no_punctuation_when_analyze_text_then_returns_no_punctuation_in_char_map() {
        let contents = &String::from("!\"/$%?&*()'.:asbngfngf");

        let (chars, _words) = analyze_text(contents, false);

        assert!(chars.iter().all(|(entry, _value)| !PUNCTUATION.contains(entry)));
    }

    #[test]
    fn given_show_punctuation_and_text_with_punctuation_when_analyze_text_then_returns_no_punctuation_in_char_map() {
        let contents = &String::from("!\"/$%?&*()'.:asbngfngf");

        let (chars, _words) = analyze_text(contents, true);

        assert!(chars.iter().any(|(entry, _value)| PUNCTUATION.contains(entry)));
    }
}