use std::fs::File;
use std::io::Read;

pub mod analyze_text;

pub fn get_contents_from_filepath(filepath: String) -> String {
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