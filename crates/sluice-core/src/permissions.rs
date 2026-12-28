//! The rights of files and folders on a server, as Unix counts them.

/// Read, write and run for the owner, the group and all others.
const RIGHTS: u32 = 0o777;
/// Those and the set-user, set-group and sticky bits.
const ALL_BITS: u32 = 0o7777;
/// What the owner needs to list a folder and to reach what is in it.
const OWNER_REACH: u32 = 0o500;

/// Which bits to switch on and which off. A bit in neither stays as each file has it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModeChange {
    /// Bits to switch on.
    pub set: u32,
    /// Bits to switch off.
    pub clear: u32,
}

impl ModeChange {
    /// From a number such as `755` or `4755`. Three digits leave the special bits as they
    /// are, four say them too.
    #[must_use]
    pub fn from_octal(text: &str) -> Option<Self> {
        let digits = text.chars().all(|digit| digit.is_digit(8));
        if !digits || !matches!(text.len(), 3 | 4) {
            return None;
        }
        let mode = u32::from_str_radix(text, 8).ok()?;
        let said = if text.len() == 4 { ALL_BITS } else { RIGHTS };
        Some(Self {
            set: mode,
            clear: said & !mode,
        })
    }

    /// Says what one bit shall be.
    pub fn switch(&mut self, bit: u32, on: bool) {
        let (to, from) = if on {
            (&mut self.set, &mut self.clear)
        } else {
            (&mut self.clear, &mut self.set)
        };
        *to |= bit;
        *from &= !bit;
    }

    /// `mode` with this change made.
    #[must_use]
    pub fn apply(self, mode: u32) -> u32 {
        (mode & !self.clear) | self.set
    }

    /// What a file gets whose rights are `old`. `None` if they are unknown and the change
    /// does not say every right itself.
    #[must_use]
    pub fn result_for(self, old: Option<u32>) -> Option<u32> {
        let complete = (self.set | self.clear) & RIGHTS == RIGHTS;
        old.or_else(|| complete.then_some(0))
            .map(|mode| self.apply(mode))
    }
}

/// The rights of several files at once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommonMode {
    /// Bits all of them have.
    pub on: u32,
    /// Bits only some of them have.
    pub mixed: u32,
}

impl CommonMode {
    /// What the files have in common. Unknown rights make every right mixed.
    #[must_use]
    pub fn of(modes: impl IntoIterator<Item = Option<u32>>) -> Self {
        let (mut all, mut any, mut unknown, mut some) = (ALL_BITS, 0, false, false);
        for mode in modes {
            match mode {
                Some(mode) => (all, any, some) = (all & mode, any | mode, true),
                None => unknown = true,
            }
        }
        let on = if some { all } else { 0 };
        let mixed = any & !on;
        if unknown {
            Self {
                on: on & !RIGHTS,
                mixed: mixed | RIGHTS,
            }
        } else {
            Self { on, mixed }
        }
    }

    /// How they stand once `change` is made.
    #[must_use]
    pub fn changed(self, change: ModeChange) -> Self {
        Self {
            on: change.apply(self.on),
            mixed: self.mixed & !(change.set | change.clear),
        }
    }

    /// The one mode, if all nine rights are the same for every file.
    #[must_use]
    pub fn mode(self) -> Option<u32> {
        (self.mixed & RIGHTS == 0).then_some(self.on)
    }
}

/// The number of a mode: three digits, four if a special bit is set.
#[must_use]
pub fn octal(mode: u32) -> String {
    if mode & !RIGHTS == 0 {
        format!("{mode:03o}")
    } else {
        format!("{mode:04o}")
    }
}

/// The mode the way `ls` writes it, such as `rwxr-xr-x`.
#[must_use]
pub fn symbols(mode: u32) -> String {
    (0..9)
        .map(|index| {
            let on = mode & (0o400 >> index) != 0;
            // Set-user, set-group and sticky take the place of the `x`.
            let special = index % 3 == 2 && mode & (0o4000 >> (index / 3)) != 0;
            match (special, on) {
                (true, true) if index == 8 => 't',
                (true, false) if index == 8 => 'T',
                (true, true) => 's',
                (true, false) => 'S',
                (false, true) => ['r', 'w', 'x'][index % 3],
                (false, false) => '-',
            }
        })
        .collect()
}

/// Whether a folder has to be changed after its content, because the change takes from
/// the owner what is needed to get inside.
#[must_use]
pub fn closes_folder(old: Option<u32>, new: u32) -> bool {
    old.unwrap_or(RIGHTS) & !new & OWNER_REACH != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_digits_keep_the_special_bits_and_four_say_them() {
        let three = ModeChange::from_octal("755").unwrap();
        assert_eq!(three.apply(0o4600), 0o4755);
        let four = ModeChange::from_octal("0755").unwrap();
        assert_eq!(four.apply(0o4600), 0o755);
        for wrong in ["", "75", "758", "+75", "07555", "rwx"] {
            assert_eq!(ModeChange::from_octal(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn what_differs_stays_until_it_is_said() {
        let both = CommonMode::of([Some(0o644), Some(0o755)]);
        assert_eq!((both.on, both.mixed), (0o644, 0o111));
        assert_eq!(both.mode(), None);

        let mut change = ModeChange::default();
        change.switch(0o020, true);
        assert_eq!((change.apply(0o644), change.apply(0o755)), (0o664, 0o775));
        change.switch(0o020, false);
        change.switch(0o111, false);
        assert_eq!(both.changed(change).mode(), Some(0o644));
    }

    #[test]
    fn unknown_rights_need_every_right_said() {
        assert_eq!(CommonMode::of([Some(0o644), None]).mixed, 0o777);
        let mut partial = ModeChange::default();
        partial.switch(0o400, true);
        assert_eq!(partial.result_for(None), None);
        assert_eq!(partial.result_for(Some(0o044)), Some(0o444));
        let whole = ModeChange::from_octal("640").unwrap();
        assert_eq!(whole.result_for(None), Some(0o640));
    }

    #[test]
    fn modes_are_written_as_numbers_and_letters() {
        assert_eq!(octal(0o44), "044");
        assert_eq!(octal(0o1777), "1777");
        assert_eq!(symbols(0o755), "rwxr-xr-x");
        assert_eq!(symbols(0o5754), "rwsr-xr-T");
        assert_eq!(symbols(0o2745), "rwxr-Sr-x");
    }

    #[test]
    fn a_folder_that_shuts_the_owner_out_comes_last() {
        assert!(closes_folder(Some(0o755), 0o600));
        assert!(closes_folder(None, 0o200));
        assert!(!closes_folder(Some(0o755), 0o700));
        assert!(!closes_folder(Some(0o000), 0o755));
    }
}
