// Classe per la validazione dei file csv

use std::path::{PathBuf};

pub struct CsvValidator;

impl CsvValidator {

    pub fn validate(path: PathBuf) -> bool  {

        if !path.exists() {
            return false;
        }
        if !path.is_file() {
            return false;
        }
        if !CsvValidator::is_csv(path.clone()).unwrap() {
            return false;
        }
        if CsvValidator::has_too_many_lines(std::fs::read_to_string(path.clone()).unwrap()) {
            return false;
        }

        true
    }

    //Valida se ü un file a estensione csv
    pub fn is_csv(path: PathBuf) -> Result<bool, std::io::Error> {
        let extension = path.extension().unwrap();
        Ok(extension == "csv")
    }

    pub fn has_too_many_lines(line: String) -> bool {
        line.lines().count() > 1000
    }

    pub fn validate_line(line: String) ->  String{
        let trimmed_line: String = line.trim().parse().unwrap();
        trimmed_line
    }

    pub fn trim_line(line: String) -> String{
        line.trim().parse().unwrap()
    }

}