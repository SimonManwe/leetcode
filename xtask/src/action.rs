use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    str::FromStr,
};

use crate::error::XTaskError;

const TEMPLATE_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/templates/leetcode_template.rs"
);

const RAW_LEETCODE_SOURCE_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../leetcode/src");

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

        if let Some(parent_dir) = final_path.parent() {
            fs::create_dir_all(parent_dir)?;
        }

        let mut challenge_file = fs::File::create(final_path)?;
        challenge_file.write_all(challenge_content.as_bytes())?;

        Ok(())
    }

    fn leet_task_to_path(&self, leet_task: &str) -> Result<PathBuf, io::Error> {
        let canonicalized_reopo_path = Path::new(RAW_LEETCODE_SOURCE_ROOT).canonicalize()?;
        let final_challenge_path = canonicalized_reopo_path
            .join(leet_task)
            .with_extension("rs");

        return Ok(final_challenge_path);
    }
}
