//! Community roles and the role/permission helper matrix.

/// Role of a user within a community.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    Owner,
    Admin,
    Member,
}

impl Role {
    /// Database and wire representation.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Member => "member",
        }
    }

    /// Parse a database/wire role string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "owner" => Some(Self::Owner),
            "admin" => Some(Self::Admin),
            "member" => Some(Self::Member),
            _ => None,
        }
    }

    /// Whether this role can update the community, rotate the invite code, and
    /// manage channels.
    pub const fn can_manage_community(self) -> bool {
        matches!(self, Self::Owner | Self::Admin)
    }

    /// Whether this role sees the community's `invite_code`.
    pub const fn can_view_invite_code(self) -> bool {
        self.can_manage_community()
    }

    /// Whether this role may delete the community (owner only).
    pub const fn can_delete_community(self) -> bool {
        matches!(self, Self::Owner)
    }

    /// Whether this role may change member roles at all.
    pub const fn can_manage_members(self) -> bool {
        self.can_manage_community()
    }

    /// Whether this role may create, update, or delete channels.
    pub const fn can_manage_channels(self) -> bool {
        self.can_manage_community()
    }

    /// Whether this role may assign `new_role` to another member.
    ///
    /// Owners may assign any role (assigning `owner` to another member is an
    /// ownership transfer); admins may assign `admin` or `member`.
    pub const fn can_assign_role(self, new_role: Role) -> bool {
        match self {
            Self::Owner => true,
            Self::Admin => matches!(new_role, Self::Admin | Self::Member),
            Self::Member => false,
        }
    }

    /// Whether this role may change the role of a different member whose
    /// current role is `target_role`.
    ///
    /// Admins may act on non-owner targets (including other admins); owners
    /// may act on non-owner targets (the owner cannot target another owner).
    pub const fn can_change_other_role(self, target_role: Role) -> bool {
        match self {
            Self::Owner => !matches!(target_role, Self::Owner),
            Self::Admin => !matches!(target_role, Self::Owner),
            Self::Member => false,
        }
    }

    /// Whether this role may kick a different member whose current role is
    /// `target_role`. Owners may kick admins/members; admins may kick only
    /// members; members cannot kick others.
    pub const fn can_kick(self, target_role: Role) -> bool {
        match self {
            Self::Owner => !matches!(target_role, Self::Owner),
            Self::Admin => matches!(target_role, Self::Member),
            Self::Member => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_string_roundtrip() {
        for role in [Role::Owner, Role::Admin, Role::Member] {
            assert_eq!(Role::parse(role.as_str()), Some(role));
        }
        assert_eq!(Role::parse("Owner"), None);
        assert_eq!(Role::parse("superadmin"), None);
        assert_eq!(Role::parse(""), None);
    }

    #[test]
    fn permission_matrix_matches_phase_2_rules() {
        let roles = [Role::Owner, Role::Admin, Role::Member];
        // Community-level capabilities.
        for role in roles {
            assert_eq!(
                role.can_manage_community(),
                matches!(role, Role::Owner | Role::Admin)
            );
            assert_eq!(role.can_view_invite_code(), role.can_manage_community());
            assert_eq!(role.can_manage_channels(), role.can_manage_community());
            assert_eq!(role.can_manage_members(), role.can_manage_community());
            assert_eq!(role.can_delete_community(), role == Role::Owner);
        }

        // Role assignment rules.
        assert!(Role::Owner.can_assign_role(Role::Owner));
        assert!(Role::Owner.can_assign_role(Role::Admin));
        assert!(Role::Owner.can_assign_role(Role::Member));
        assert!(!Role::Admin.can_assign_role(Role::Owner));
        assert!(Role::Admin.can_assign_role(Role::Admin));
        assert!(Role::Admin.can_assign_role(Role::Member));
        for target in roles {
            assert!(!Role::Member.can_assign_role(target));
        }

        // Changing other members: admins act on admins/members, not owner.
        for target in roles {
            assert_eq!(
                Role::Owner.can_change_other_role(target),
                target != Role::Owner
            );
            assert_eq!(
                Role::Admin.can_change_other_role(target),
                target != Role::Owner
            );
            assert!(!Role::Member.can_change_other_role(target));
        }

        // Kicking others.
        assert!(Role::Owner.can_kick(Role::Admin));
        assert!(Role::Owner.can_kick(Role::Member));
        assert!(!Role::Owner.can_kick(Role::Owner));
        assert!(!Role::Admin.can_kick(Role::Owner));
        assert!(!Role::Admin.can_kick(Role::Admin));
        assert!(Role::Admin.can_kick(Role::Member));
        for target in roles {
            assert!(!Role::Member.can_kick(target));
        }
    }
}
