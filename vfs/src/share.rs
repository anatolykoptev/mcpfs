// Modified in OxMCP.
use std::collections::BTreeSet;

#[cfg(not(unix))]
use anyhow::bail;
use anyhow::{Context, Result};

/// The local users and groups a mount shares with, resolved at startup from
/// `--share-user` and `--share-group`. The owner's uid is always included.
#[derive(Clone, Debug)]
pub struct ShareUsers {
    users: BTreeSet<u32>,
    owner_uid: u32,
}

/// The local caller of one tool call, for the policy command's input.
#[derive(Clone, Debug)]
pub struct Caller {
    pub uid: u32,
    pub user: Option<String>,
}

impl ShareUsers {
    /// Whether `uid` is the owner, a shared user, root, or in a shared group.
    pub fn authorize(&self, uid: u32, gids: &[u32]) -> bool {
        uid == 0 || self.users.contains(&uid) || gids.iter().any(|gid| self.users.contains(gid))
    }

    /// The caller for a tool call, or `None` when the uid is not authorized.
    pub fn caller(&self, uid: u32, gids: &[u32]) -> Option<Caller> {
        if !self.authorize(uid, gids) {
            return None;
        }
        let user = (uid != self.owner_uid).then(|| user_name(uid));
        Some(Caller { uid, user })
    }

    /// The owner's uid, reported for calls that carry no explicit caller.
    pub fn owner_uid(&self) -> u32 {
        self.owner_uid
    }
}

/// Resolve the mount-wide `--share-user` and `--share-group` lists.
pub fn parse_share_users(users: &[String], groups: &[String]) -> Result<ShareUsers> {
    let owner_uid = mount_owner_uid();
    let mut allowed = resolve_users(users)?;
    allowed.extend(resolve_groups(groups)?);
    allowed.insert(owner_uid);
    Ok(ShareUsers {
        users: allowed,
        owner_uid,
    })
}

/// The running user's uid, the owner of every mount.
pub(crate) fn current_uid() -> u32 {
    mount_owner_uid()
}

#[cfg(unix)]
fn resolve_users(entries: &[String]) -> Result<BTreeSet<u32>> {
    let mut users = BTreeSet::new();
    for entry in entries {
        let uid = match entry.parse::<u32>() {
            Ok(uid) => uid,
            Err(_) => nix::unistd::User::from_name(entry)
                .with_context(|| format!("resolving --share-user {entry:?}"))?
                .with_context(|| format!("unknown user {entry:?}"))?
                .uid
                .as_raw(),
        };
        users.insert(uid);
    }
    Ok(users)
}

#[cfg(not(unix))]
fn resolve_users(_entries: &[String]) -> Result<BTreeSet<u32>> {
    bail!("--share-user is not supported on this platform")
}

#[cfg(unix)]
fn resolve_groups(entries: &[String]) -> Result<BTreeSet<u32>> {
    let mut groups = BTreeSet::new();
    for entry in entries {
        let gid = match entry.parse::<u32>() {
            Ok(gid) => gid,
            Err(_) => nix::unistd::Group::from_name(entry)
                .with_context(|| format!("resolving --share-group {entry:?}"))?
                .with_context(|| format!("unknown group {entry:?}"))?
                .gid
                .as_raw(),
        };
        groups.insert(gid);
    }
    Ok(groups)
}

#[cfg(not(unix))]
fn resolve_groups(_entries: &[String]) -> Result<BTreeSet<u32>> {
    bail!("--share-group is not supported on this platform")
}

#[cfg(unix)]
fn user_name(uid: u32) -> String {
    nix::unistd::User::from_uid(nix::unistd::Uid::from_raw(uid))
        .ok()
        .flatten()
        .map(|user| user.name)
        .unwrap_or_else(|| uid.to_string())
}

#[cfg(not(unix))]
fn user_name(uid: u32) -> String {
    uid.to_string()
}

#[cfg(unix)]
fn mount_owner_uid() -> u32 {
    nix::unistd::geteuid().as_raw()
}

#[cfg(not(unix))]
fn mount_owner_uid() -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_users_include_the_owner_and_exclude_others() {
        let owner = mount_owner_uid();
        let other = owner.saturating_add(1000);
        let share = parse_share_users(&[other.to_string()], &[]).unwrap();
        assert!(share.authorize(owner, &[]));
        assert!(share.authorize(other, &[]));
        assert!(share.authorize(0, &[]));
        assert!(!share.authorize(owner.saturating_add(1), &[]));
    }

    #[test]
    fn shared_groups_admit_their_members() {
        let share = parse_share_users(&[], &["wheel".into()]).unwrap();
        // wheel is the owner's group; a group listed here must still authorize
        // its members through their gid, whatever their uid.
        let gid = nix::unistd::Group::from_name("wheel")
            .unwrap()
            .unwrap()
            .gid
            .as_raw();
        assert!(share.authorize(u32::MAX, &[gid]));
        assert!(!share.authorize(u32::MAX, &[]));
    }

    #[test]
    fn an_unknown_user_or_group_is_an_error() {
        let error = parse_share_users(&["no-such-user-oxmcp".into()], &[]).unwrap_err();
        assert!(format!("{error:#}").contains("unknown user"), "{error:#}");
        let error = parse_share_users(&[], &["no-such-group-oxmcp".into()]).unwrap_err();
        assert!(format!("{error:#}").contains("unknown group"), "{error:#}");
    }

    #[test]
    fn the_owner_caller_has_no_user_name() {
        let owner = mount_owner_uid();
        let share = parse_share_users(&[owner.to_string()], &[]).unwrap();
        let caller = share.caller(owner, &[]).unwrap();
        assert_eq!(caller.uid, owner);
        assert_eq!(caller.user, None);
    }
}
