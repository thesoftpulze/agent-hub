use std::collections::BTreeSet;
use std::path::Path;

use crate::agent::validate_name;
use crate::{Error, Home, Result, fs};

/// Makes `dir` contain a symlink for each of the given shared skills and no others.
pub fn link_skills(home: &Home, skills: &BTreeSet<String>, dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)?;
    for entry in dir.read_dir().map_err(Error::io(dir))? {
        let path = entry.map_err(Error::io(dir))?.path();
        let wanted = path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| skills.contains(name));
        if path.is_symlink() && !wanted {
            std::fs::remove_file(&path).map_err(Error::io(&path))?;
        }
    }
    for skill in skills {
        fs::ensure_symlink(&home.skill_dir(skill), &dir.join(skill))?;
    }
    Ok(())
}

pub fn check_skill(home: &Home, name: &str) -> Result<()> {
    validate_name(name)?;
    let path = home.skill_dir(name).join("SKILL.md");
    if path.is_file() {
        Ok(())
    } else {
        Err(Error::UnknownSkill {
            name: name.to_owned(),
            path,
        })
    }
}
