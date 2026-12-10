use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process,
    str::FromStr,
};

use crate::error::XTaskError;

const TEMPLATE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/templates/leetcode_template.rs"
);

const RAW_LEETCODE_SOURCE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../leetcode");

#[derive(Debug)]
pub enum Action {
    Create,
}

impl FromStr for Action {
    type Err = XTaskError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.to_lowercase().as_str() {
            "new" => Ok(Action::Create),
            _ => Err(XTaskError::InvalidAction),
        }
    }
}

impl Action {
    pub fn execute_with_cli_args(&mut self, args: Vec<String>) -> Result<(), XTaskError> {
        match self {
            Self::Create => self.create_action(args),
        }
    }

    fn create_action(&self, args: Vec<String>) -> Result<(), XTaskError> {
        let final_path = self.leet_task_to_path(&args[2])?;

        if fs::exists(&final_path)? {
            return Err(XTaskError::IOError(io::Error::other(
                "Challenge already exists",
            )));
        }

        let template_content = fs::read_to_string(TEMPLATE_PATH)?;

        let challenge_name = final_path
            .file_stem()
            .expect("no challenge name provided")
            .to_str()
            .expect("Invalid Challenge Name Encoding");

        let challenge_content = template_content.replace("{challenge_name}", challenge_name);

        let challenge_dir = final_path
            .parent()
            .ok_or(io::Error::other("couldnt resolve path"))?;

        fs::create_dir_all(challenge_dir)?;

        let mut challenge_file = fs::File::create(&final_path)?;
        challenge_file.write_all(challenge_content.as_bytes())?;

        self.load_challenge_module(challenge_dir, challenge_name)?;
        self.format_project()?;
        Ok(())
    }

    fn leet_task_to_path(&self, leet_task: &str) -> Result<PathBuf, io::Error> {
        let canonicalized_repo_path = Path::new(RAW_LEETCODE_SOURCE_ROOT).canonicalize()?;
        let final_challenge_path = canonicalized_repo_path
            .join("src")
            .join(leet_task)
            .with_extension("rs");

        return Ok(final_challenge_path);
    }

    fn load_challenge_module(
        &self,
        challenge_path: &Path,
        challenge_name: &str,
    ) -> Result<(), XTaskError> {
        let mut path_reverse_iterator = challenge_path.ancestors();

        let max_load_depth = 5;
        let mut curr_iter_depth = 0;

        let mut latest_module: &str = challenge_name;

        while max_load_depth > curr_iter_depth {
            curr_iter_depth += 1;

            let path_to_check = path_reverse_iterator
                .next()
                .ok_or(io::Error::other("Could not resolve path"))?;

            let load_module_str = format!("pub mod {};", latest_module);

            if path_to_check.ends_with("leetcode/src") {
                self.process_src_directory(path_to_check, &load_module_str)?;
                break;
            }

            self.process_module_directory(path_to_check, &load_module_str)?;

            latest_module = path_to_check
                .file_stem()
                .ok_or(io::Error::other("Invalid file-name on path"))?
                .to_str()
                .unwrap();
        }

        Ok(())
    }

    fn process_src_directory(
        &self,
        src_dir: &Path,
        load_module_str: &str,
    ) -> Result<(), XTaskError> {
        let mut lib_file = fs::OpenOptions::new()
            .read(true)
            .create(true)
            .append(true)
            .open(src_dir.join("lib.rs"))?;

        let mut file_content = String::new();
        lib_file.read_to_string(&mut file_content)?;

        if file_content.contains(&load_module_str) {
            return Ok(());
        }

        writeln!(lib_file, "{}", load_module_str)?;
        Ok(())
    }

    fn process_module_directory(
        &self,
        module_path: &Path,
        load_module_str: &str,
    ) -> Result<(), XTaskError> {
        let mut module_file = fs::OpenOptions::new()
            .read(true)
            .create(true)
            .append(true)
            .open(module_path.join("mod.rs"))?;

        let mut file_content = String::new();
        module_file.read_to_string(&mut file_content)?;

        if !file_content.contains(&load_module_str) {
            writeln!(module_file, "{}", load_module_str)?;
        }

        Ok(())
    }

    fn format_project(&self) -> Result<(), XTaskError> {
        let canonicalized_repo_path = Path::new(RAW_LEETCODE_SOURCE_ROOT).canonicalize()?;

        let cargo = env!("CARGO");

        let output = process::Command::new(cargo)
            .arg("fmt")
            .current_dir(canonicalized_repo_path)
            .output()?;

        if !output.status.success() {
            let formatter_error = String::from_utf8_lossy(&output.stderr);

            return Err(XTaskError::IOError(io::Error::other(format!(
                "Formatter Error: {formatter_error}"
            ))));
        }

        Ok(())
    }
}
