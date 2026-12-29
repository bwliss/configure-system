// SPDX-License-Identifier: MPL-2.0
//! Local user account inspection and editing helpers, matching Lucid's
//! `usertool.py` options (profile, avatar, shell, account type, groups,
//! password, lock, create/delete).
//!
//! Reads `/etc/passwd`, `/etc/group`, and `/etc/shells` directly so probing
//! works even when `org.freedesktop.Accounts` is masked or unavailable.
//! Privileged mutations are batched into a single `pkexec sh -c ...` call so
//! the polkit agent only prompts once, and passwords are always passed on
//! stdin (never on argv).

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

const ADMIN_GROUPS: &[&str] = &["wheel", "sudo"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountType {
    Standard = 0,
    Admin = 1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PasswordMode {
    Regular = 0,
    SetAtLogin = 1,
    None = 2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserAccount {
    pub uid: u32,
    pub name: String,
    pub real_name: String,
    pub account_type: AccountType,
    pub avatar: Option<String>,
    pub locked: bool,
    pub shell: String,
    pub home: String,
    pub email: String,
    pub location: String,
    pub groups: Vec<String>,
    pub is_me: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsersSnapshot {
    pub me: u32,
    pub users: Vec<UserAccount>,
    pub shells: Vec<String>,
    pub groups: Vec<String>,
    pub can_admin: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserPatch {
    pub real_name: Option<String>,
    pub user_name: Option<String>,
    pub email: Option<String>,
    pub location: Option<String>,
    pub shell: Option<String>,
    pub account_type: Option<AccountType>,
    pub locked: Option<bool>,
    pub groups: Option<Vec<String>>,
    /// Empty string clears the avatar; non-empty copies the image.
    pub avatar: Option<String>,
    pub password: Option<String>,
    pub password_mode: Option<PasswordMode>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserSpec {
    pub name: String,
    #[serde(default)]
    pub real_name: String,
    #[serde(default = "default_standard")]
    pub account_type: AccountType,
    pub shell: Option<String>,
    #[serde(default)]
    pub groups: Vec<String>,
    pub password: Option<String>,
    pub password_mode: Option<PasswordMode>,
}

fn default_standard() -> AccountType {
    AccountType::Standard
}

pub fn validate_username(name: &str) -> Result<(), String> {
    let trimmed = name.trim();
    let bytes = trimmed.as_bytes();
    if bytes.is_empty() || bytes.len() > 32 {
        return Err("Username must be 1 to 32 characters.".to_owned());
    }
    let first = bytes[0];
    if !(first.is_ascii_lowercase() || first == b'_') {
        return Err(
            "Username must start with a lowercase letter or underscore.".to_owned(),
        );
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
    {
        return Err(
            "Username may only use lowercase letters, digits, '-' and '_'.".to_owned(),
        );
    }
    Ok(())
}

/// Prefer `/usr/bin/<name>` when it refers to the same executable as `/bin/<name>`.
pub fn canon_shell(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let Some(base) = Path::new(trimmed).file_name().and_then(|s| s.to_str()) else {
        return trimmed.to_owned();
    };
    let usr_bin = format!("/usr/bin/{base}");
    if usr_bin != trimmed && Path::new(&usr_bin).exists() && Path::new(trimmed).exists() {
        if let (Ok(a), Ok(b)) = (fs::metadata(&usr_bin), fs::metadata(trimmed)) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if a.dev() == b.dev() && a.ino() == b.ino() {
                    return usr_bin;
                }
            }
            #[cfg(not(unix))]
            {
                let _ = (a, b);
            }
        }
    }
    trimmed.to_owned()
}

pub fn list_shells() -> Vec<String> {
    let Ok(text) = fs::read_to_string("/etc/shells") else {
        return vec!["/bin/bash".to_owned()];
    };
    let mut out = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || !Path::new(trimmed).exists() {
            continue;
        }
        let canon = canon_shell(trimmed);
        if !out.contains(&canon) {
            out.push(canon);
        }
    }
    if out.is_empty() {
        out.push("/bin/bash".to_owned());
    }
    out
}

pub fn avatar_for(name: &str, home: &str) -> Option<String> {
    if !name.is_empty() {
        let user_meta = format!("/var/lib/AccountsService/users/{name}");
        if let Ok(text) = fs::read_to_string(&user_meta) {
            for line in text.lines() {
                if let Some(icon) = line.trim().strip_prefix("Icon=") {
                    let icon = icon.trim();
                    if !icon.is_empty() && Path::new(icon).is_file() {
                        return Some(icon.to_owned());
                    }
                }
            }
        }
    }
    let candidates = [
        format!("/var/lib/AccountsService/icons/{name}"),
        format!("{home}/.face"),
        format!("{home}/.face.icon"),
    ];
    for candidate in candidates {
        let p = Path::new(&candidate);
        if p.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn current_uid() -> u32 {
    #[cfg(unix)]
    {
        // libc is not a direct dep of configure-system; fall back to `id -u`.
        if let Ok(out) = Command::new("id").arg("-u").output() {
            if let Ok(s) = std::str::from_utf8(&out.stdout) {
                if let Ok(uid) = s.trim().parse::<u32>() {
                    return uid;
                }
            }
        }
    }
    0
}

fn parse_groups(text: &str) -> Vec<(String, u32, Vec<String>)> {
    text.lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            let mut fields = trimmed.split(':');
            let name = fields.next()?.to_owned();
            let _pw = fields.next()?;
            let gid = fields.next()?.parse::<u32>().ok()?;
            let members = fields
                .next()
                .unwrap_or("")
                .split(',')
                .filter(|m| !m.is_empty())
                .map(str::to_owned)
                .collect();
            Some((name, gid, members))
        })
        .collect()
}

pub fn parse_passwd_users(passwd_text: &str, group_text: &str, me: u32) -> Vec<UserAccount> {
    let groups = parse_groups(group_text);
    let mut users = Vec::new();
    for line in passwd_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut fields = trimmed.split(':');
        let Some(name) = fields.next() else {
            continue;
        };
        let _pw = fields.next();
        let Some(uid) = fields.next().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        let Some(gid) = fields.next().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if !(1000..65534).contains(&uid) {
            continue;
        }
        let gecos = fields.next().unwrap_or("");
        let mut gecos_parts = gecos.split(',');
        let real_name = gecos_parts.next().unwrap_or("").to_owned();
        let location = gecos_parts.next().unwrap_or("").to_owned();
        let _work_phone = gecos_parts.next();
        let _home_phone = gecos_parts.next();
        let email = gecos_parts.next().unwrap_or("").to_owned();
        let home = fields.next().unwrap_or("").to_owned();
        let shell = canon_shell(fields.next().unwrap_or(""));

        let mut member_groups = BTreeSet::new();
        for (gname, ggid, members) in &groups {
            if *ggid == gid || members.iter().any(|m| m == name) {
                member_groups.insert(gname.clone());
            }
        }
        let is_admin = member_groups
            .iter()
            .any(|g| ADMIN_GROUPS.contains(&g.as_str()));
        let avatar = avatar_for(name, &home);
        users.push(UserAccount {
            uid,
            name: name.to_owned(),
            real_name,
            account_type: if is_admin {
                AccountType::Admin
            } else {
                AccountType::Standard
            },
            avatar,
            locked: false,
            shell,
            home,
            email,
            location,
            groups: member_groups.into_iter().collect(),
            is_me: uid == me,
        });
    }
    users.sort_by_key(|u| (!u.is_me, u.uid));
    users
}

pub fn list_groups() -> Vec<String> {
    let Ok(passwd_text) = fs::read_to_string("/etc/passwd") else {
        return Vec::new();
    };
    let Ok(group_text) = fs::read_to_string("/etc/group") else {
        return Vec::new();
    };
    let people: BTreeSet<&str> = passwd_text
        .lines()
        .filter_map(|line| line.split(':').next())
        .collect();
    let mut out = BTreeSet::new();
    for (name, gid, _) in parse_groups(&group_text) {
        if name.starts_with("systemd-")
            || name.starts_with('_')
            || people.contains(name.as_str())
            || ADMIN_GROUPS.contains(&name.as_str())
            || name == "root"
            || name == "nobody"
        {
            continue;
        }
        if gid < 900 && gid != 0 {
            continue;
        }
        out.insert(name);
    }
    out.into_iter().collect()
}

pub fn snapshot() -> Result<UsersSnapshot, String> {
    let me = current_uid();
    let passwd_text =
        fs::read_to_string("/etc/passwd").map_err(|err| format!("read /etc/passwd: {err}"))?;
    let group_text = fs::read_to_string("/etc/group").unwrap_or_default();
    let users = parse_passwd_users(&passwd_text, &group_text, me);
    let can_admin = users
        .iter()
        .find(|u| u.is_me)
        .is_some_and(|u| u.account_type == AccountType::Admin)
        || me == 0;
    Ok(UsersSnapshot {
        me,
        users,
        shells: list_shells(),
        groups: list_groups(),
        can_admin,
    })
}

fn sh_quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for ch in s.chars() {
        if ch == '\'' {
            out.push_str("'\\''");
        } else {
            out.push(ch);
        }
    }
    out.push('\'');
    out
}

/// Set the current user's `~/.face` directly (no root required).
pub fn set_self_avatar(source: &Path) -> Result<PathBuf, String> {
    if !source.is_file() {
        return Err(format!("avatar file not found: {}", source.display()));
    }
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_owned())?;
    let dest = home.join(".face");
    fs::copy(source, &dest).map_err(|err| format!("copy avatar: {err}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o644));
    }
    Ok(dest)
}

/// Remove the current user's `~/.face`.
pub fn clear_self_avatar() -> Result<(), String> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set".to_owned())?;
    let dest = home.join(".face");
    if dest.exists() {
        fs::remove_file(&dest).map_err(|err| format!("remove avatar: {err}"))?;
    }
    Ok(())
}

/// Build the single shell script passed to `pkexec sh -c ...` for a user patch.
pub fn build_apply_script(user: &UserAccount, patch: &UserPatch) -> Result<Vec<String>, String> {
    let mut cmds = Vec::new();
    let mut target_name = user.name.clone();

    if let Some(new_name) = patch.user_name.as_deref().map(str::trim) {
        if !new_name.is_empty() && new_name != user.name {
            validate_username(new_name)?;
            cmds.push(format!(
                "usermod -l {} {}",
                sh_quote(new_name),
                sh_quote(&target_name)
            ));
            target_name = new_name.to_owned();
        }
    }

    if patch.real_name.is_some() || patch.location.is_some() || patch.email.is_some() {
        let real = patch
            .real_name
            .as_deref()
            .unwrap_or(&user.real_name)
            .replace([',', ':'], " ");
        let loc = patch
            .location
            .as_deref()
            .unwrap_or(&user.location)
            .replace([',', ':'], " ");
        let email = patch
            .email
            .as_deref()
            .unwrap_or(&user.email)
            .replace([',', ':'], " ");
        let gecos = format!("{real},{loc},,,{email}");
        cmds.push(format!(
            "usermod -c {} {}",
            sh_quote(&gecos),
            sh_quote(&target_name)
        ));
    }

    if let Some(shell) = patch.shell.as_deref().map(str::trim) {
        if !shell.is_empty() && shell != user.shell {
            cmds.push(format!(
                "usermod -s {} {}",
                sh_quote(shell),
                sh_quote(&target_name)
            ));
        }
    }

    if let Some(kind) = patch.account_type {
        let is_admin_now = user.account_type == AccountType::Admin;
        match (is_admin_now, kind) {
            (false, AccountType::Admin) => {
                cmds.push(format!("usermod -aG wheel {}", sh_quote(&target_name)));
            }
            (true, AccountType::Standard) => {
                for g in ADMIN_GROUPS {
                    if user.groups.iter().any(|ug| ug == g) {
                        cmds.push(format!("gpasswd -d {} {}", sh_quote(&target_name), g));
                    }
                }
            }
            _ => {}
        }
    }

    if let Some(wanted) = patch.groups.as_ref() {
        let have: BTreeSet<&str> = user.groups.iter().map(String::as_str).collect();
        let want: BTreeSet<&str> = wanted.iter().map(String::as_str).collect();
        for g in want.difference(&have) {
            if !ADMIN_GROUPS.contains(g) {
                cmds.push(format!(
                    "gpasswd -a {} {}",
                    sh_quote(&target_name),
                    sh_quote(g)
                ));
            }
        }
        for g in have.difference(&want) {
            if !ADMIN_GROUPS.contains(g) && *g != user.name {
                cmds.push(format!(
                    "gpasswd -d {} {}",
                    sh_quote(&target_name),
                    sh_quote(g)
                ));
            }
        }
    }

    if let Some(avatar) = patch.avatar.as_deref() {
        let icon_dest = format!("/var/lib/AccountsService/icons/{target_name}");
        if avatar.is_empty() {
            cmds.push(format!("rm -f {}", sh_quote(&icon_dest)));
        } else {
            cmds.push(format!(
                "install -m 0644 {} {}",
                sh_quote(avatar),
                sh_quote(&icon_dest)
            ));
        }
    }

    if let Some(mode) = patch.password_mode {
        match mode {
            PasswordMode::SetAtLogin => {
                cmds.push(format!("passwd -e {}", sh_quote(&target_name)));
            }
            PasswordMode::None => {
                cmds.push(format!("passwd -d {}", sh_quote(&target_name)));
            }
            PasswordMode::Regular => {}
        }
    }

    if let Some(locked) = patch.locked {
        if locked {
            cmds.push(format!("usermod -L {}", sh_quote(&target_name)));
        } else {
            cmds.push(format!("usermod -U {}", sh_quote(&target_name)));
        }
    }

    Ok(cmds)
}

fn run_pkexec_script(script: &str, stdin_data: Option<&str>) -> Result<(), String> {
    let mut cmd = Command::new("pkexec");
    cmd.args(["sh", "-c", script])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if stdin_data.is_some() {
        cmd.stdin(Stdio::piped());
    } else {
        cmd.stdin(Stdio::null());
    }
    let mut child = cmd
        .spawn()
        .map_err(|err| format!("failed to launch pkexec: {err}"))?;
    if let (Some(data), Some(mut stdin)) = (stdin_data, child.stdin.take()) {
        stdin
            .write_all(data.as_bytes())
            .map_err(|err| format!("write stdin: {err}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|err| format!("wait pkexec: {err}"))?;
    if out.status.code() == Some(126) {
        return Err("Cancelled.".to_owned());
    }
    if out.status.code() == Some(127) {
        return Err("Not authorised.".to_owned());
    }
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let msg = stderr.trim().lines().last().unwrap_or("Command failed.");
        return Err(msg.to_owned());
    }
    Ok(())
}

pub fn apply_user_patch(uid: u32, patch: &UserPatch) -> Result<(), String> {
    let snap = snapshot()?;
    let user = snap
        .users
        .iter()
        .find(|u| u.uid == uid)
        .ok_or_else(|| format!("unknown uid {uid}"))?;

    // Update ~/.face locally for the current user so non-root callers get immediate sync.
    if user.is_me {
        if let Some(avatar) = patch.avatar.as_deref() {
            if avatar.is_empty() {
                let _ = clear_self_avatar();
            } else {
                set_self_avatar(Path::new(avatar))?;
            }
        }
    }

    let mut cmds = build_apply_script(user, patch)?;
    let target_name = patch
        .user_name
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&user.name);
    let stdin_pw = patch.password.as_deref().filter(|s| !s.is_empty()).map(|pw| {
        cmds.insert(0, "chpasswd".to_owned());
        format!("{target_name}:{pw}\n")
    });
    if cmds.is_empty() {
        return Ok(());
    }
    let script = cmds.join(" && ");
    run_pkexec_script(&script, stdin_pw.as_deref())
}

pub fn create_user(spec: &CreateUserSpec) -> Result<(), String> {
    validate_username(&spec.name)?;
    let mut cmds = Vec::new();
    let mut add = format!("useradd -m");
    if !spec.real_name.trim().is_empty() {
        let gecos = spec.real_name.trim().replace([',', ':'], " ");
        add.push_str(&format!(" -c {}", sh_quote(&gecos)));
    }
    if let Some(shell) = spec.shell.as_deref().map(str::trim) {
        if !shell.is_empty() {
            add.push_str(&format!(" -s {}", sh_quote(shell)));
        }
    }
    let mut extra_groups: Vec<&str> = spec
        .groups
        .iter()
        .map(String::as_str)
        .filter(|g| !g.is_empty())
        .collect();
    if spec.account_type == AccountType::Admin && !extra_groups.contains(&"wheel") {
        extra_groups.push("wheel");
    }
    if !extra_groups.is_empty() {
        add.push_str(&format!(" -G {}", sh_quote(&extra_groups.join(","))));
    }
    add.push_str(&format!(" {}", sh_quote(&spec.name)));
    cmds.push(add);

    let stdin_pw = spec.password.as_deref().filter(|s| !s.is_empty()).map(|pw| {
        cmds.push("chpasswd".to_owned());
        format!("{}:{pw}\n", spec.name)
    });
    if let Some(PasswordMode::SetAtLogin) = spec.password_mode {
        cmds.push(format!("passwd -e {}", sh_quote(&spec.name)));
    } else if let Some(PasswordMode::None) = spec.password_mode {
        cmds.push(format!("passwd -d {}", sh_quote(&spec.name)));
    }
    run_pkexec_script(&cmds.join(" && "), stdin_pw.as_deref())
}

pub fn delete_user(uid: u32, remove_files: bool) -> Result<(), String> {
    let snap = snapshot()?;
    if uid == snap.me {
        return Err("You cannot delete the account you are signed in to.".to_owned());
    }
    let user = snap
        .users
        .iter()
        .find(|u| u.uid == uid)
        .ok_or_else(|| format!("unknown uid {uid}"))?;
    let flag = if remove_files { " -r" } else { "" };
    let script = format!("userdel{flag} {}", sh_quote(&user.name));
    run_pkexec_script(&script, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn username_validation_matches_usertool() {
        assert!(validate_username("miles").is_ok());
        assert!(validate_username("_svc-1").is_ok());
        assert!(validate_username("").is_err());
        assert!(validate_username("Miles").is_err());
        assert!(validate_username("1abc").is_err());
        assert!(validate_username("a b").is_err());
    }

    #[test]
    fn parse_passwd_extracts_gecos_groups_and_admin() {
        let passwd = "\
root:x:0:0:root:/root:/bin/bash
miles:x:1000:1000:Miles Davis,Poznan,,,miles@example.com:/home/miles:/bin/zsh
guest:x:1001:1001:Guest:/home/guest:/usr/bin/bash
nobody:x:65534:65534:Nobody:/:/sbin/nologin
";
        let groups = "\
miles:x:1000:
wheel:x:998:miles
video:x:985:miles,guest
";
        let users = parse_passwd_users(passwd, groups, 1000);
        assert_eq!(users.len(), 2);
        assert_eq!(users[0].name, "miles");
        assert!(users[0].is_me);
        assert_eq!(users[0].account_type, AccountType::Admin);
        assert_eq!(users[0].real_name, "Miles Davis");
        assert_eq!(users[0].location, "Poznan");
        assert_eq!(users[0].email, "miles@example.com");
        assert_eq!(users[1].name, "guest");
        assert_eq!(users[1].account_type, AccountType::Standard);
    }

    #[test]
    fn build_apply_script_escapes_and_orders_lock_last() {
        let user = UserAccount {
            uid: 1000,
            name: "miles".into(),
            real_name: "Miles".into(),
            account_type: AccountType::Standard,
            avatar: None,
            locked: false,
            shell: "/usr/bin/bash".into(),
            home: "/home/miles".into(),
            email: String::new(),
            location: String::new(),
            groups: vec!["miles".into()],
            is_me: true,
        };
        let patch = UserPatch {
            real_name: Some("Miles O'Brien".into()),
            shell: Some("/usr/bin/zsh".into()),
            account_type: Some(AccountType::Admin),
            locked: Some(true),
            ..Default::default()
        };
        let cmds = build_apply_script(&user, &patch).unwrap();
        assert!(cmds.iter().any(|c| c.contains("Miles O'\\''Brien")));
        assert!(cmds.iter().any(|c| c.contains("usermod -s '/usr/bin/zsh' 'miles'")));
        assert!(cmds.iter().any(|c| c.contains("usermod -aG wheel 'miles'")));
        assert_eq!(cmds.last().unwrap(), "usermod -L 'miles'");
    }
}
