//! The scripts that list, unpack and pack archives with the programs of the server, and the
//! exit codes they end with.
//!
//! Whatever they make gets a name of their own beside the place it is meant for, and only
//! that name is ever removed again. Unpacking and packing end once their input closes,
//! together with everything they started.

use std::sync::Arc;

use super::Connection;
use crate::{Execution, RemoteError};

/// The exit code of a script whose archive has changed since it was listed.
pub(crate) const CHANGED: u32 = 5;
/// A name in the unpacked folder, or among those to pack, holds control characters.
pub(crate) const CONTROL: u32 = 8;
/// A link in the unpacked folder leads out of it. The error output names it.
pub(crate) const OUTSIDE: u32 = 9;
/// The name that was meant for the result exists by now.
pub(crate) const TAKEN: u32 = 10;
/// A program is missing. The error output names it.
pub(crate) const MISSING: u32 = 127;

/// What precedes the name of a missing program and of a link that leads out.
pub(crate) const MISSING_PROGRAM: &str = "sluice-missing ";
pub(crate) const LINK_OUTSIDE: &str = "sluice-outside";

/// Says what the archive looks like now, how much room is left and which program lists it,
/// and then lets that program list it. Its words: the archive, its folder and the kind.
const LIST: &str = r#"echo "$1"; echo "$1" >&2; LC_ALL=C.UTF-8; export LC_ALL; s=$(stat -c "%s %Y" -- "$2") || exit 4; echo "sluice-stamp $s"; echo "sluice-free $(df -Pk -- "$3" | tail -n 1)"; if [ "$4" = zip ]; then command -v unzip >/dev/null || { echo "sluice-missing unzip" >&2; exit 127; }; if unzip -v 2>&1 | grep -q Info-ZIP; then echo "sluice-format infozip"; exec unzip -Z -l "$2"; fi; echo "sluice-format busyzip"; exec unzip -l "$2"; fi; command -v tar >/dev/null || { echo "sluice-missing tar" >&2; exit 127; }; if tar --version 2>/dev/null | grep -q GNU; then echo "sluice-format gnutar"; exec tar -tvzf "$2" --quoting-style=escape --numeric-owner; fi; echo "sluice-format busytar"; exec tar -tvzf "$2""#;

/// Whoever reads the input ends the whole group of processes once it closes, again and
/// again until the script is gone: a program that is just being started misses the first
/// signal. The `kill` of `BusyBox` takes no `--`.
macro_rules! watched {
    () => {
        r#"echo "$1"; echo "$1" >&2; LC_ALL=C.UTF-8; export LC_ALL; exec 3<&0; { trap "" TERM; cat >/dev/null; while kill -0 $$ 2>/dev/null; do kill -TERM -$$ 2>/dev/null || kill $$; sleep 1; done; } <&3 >/dev/null 2>&1 & exec 3<&-; cd -- "$2" || exit 4; "#
    };
}

/// Removes what the script has made under `$a`, its hidden name, however it ends. It is not
/// interrupted again while it does so.
macro_rules! cleaned {
    () => {
        r#"clean() { trap "" HUP INT TERM PIPE; rm -rf -- "./$a"; }; trap "exit 1" HUP INT TERM PIPE; trap clean EXIT; "#
    };
}

/// Unpacks into a hidden folder, checks what has come out, and only then gives it the name
/// it is meant to have. Its words: the folder, the archive, what it looked like when it was
/// listed, the hidden name, the new name, the folder that everything is in or nothing, the
/// kind and [`LINKS`].
const UNPACK: &str = concat!(
    watched!(),
    r#"[ "$(stat -c "%s %Y" -- "./$3")" = "$4" ] || exit 5; a=$5; h="./$5"; t="./$6"; [ -e "$h" ] && exit 6; "#,
    cleaned!(),
    r#"if [ "$8" = zip ]; then command -v unzip >/dev/null || { echo "sluice-missing unzip" >&2; exit 127; }; m=0; unzip -v 2>&1 | grep -q Info-ZIP && m=1; mkdir -- "$h" || exit 6; unzip -n "./$3" -d "$h" </dev/null; [ $? -le $m ] || exit 7; "#,
    r#"else command -v tar >/dev/null || { echo "sluice-missing tar" >&2; exit 127; }; mkdir -- "$h" || exit 6; tar -xzvf "./$3" -C "$h" -o --no-same-permissions </dev/null || exit 7; fi; "#,
    r#"s=$h; [ -n "$7" ] && [ -d "$h/$7" ] && { [ -L "$h/$7" ] || s="$h/$7"; }; x=$(find "$s" -name "*[[:cntrl:]]*" -print | head -n 1); [ -z "$x" ] || exit 8; r=$(cd -- "$s" && pwd -P) || exit 7; x=$(find "$s" -type l -exec sh -c "$9" sh "$r" "$s" {} +); [ -z "$x" ] || { echo "sluice-outside" >&2; echo "$x" >&2; exit 9; }; "#,
    r#"find "$h" -type f -exec chmod ug-s {} +; trap "" HUP INT TERM PIPE; mkdir -- "$t" || exit 10; mv -T -- "$s" "$t" || { rmdir -- "$t"; exit 7; }"#
);

/// What checks the links of an unpacked folder, whose real path is its first word. It
/// writes the first one that leads out, and where to.
const LINKS: &str = r#"r=$1; s=$2; shift 2; for l do t=$(readlink -f -- "$l" 2>/dev/null) || t=; w=$(readlink -- "$l"); [ -n "$t" ] || case "$w" in /*|*..*) t=/ ;; *) t=$r ;; esac; case "$t/" in "$r/"*) ;; *) echo "${l#"$s"/}"; echo "$w"; exit 0 ;; esac; done"#;

/// Packs into a hidden file and gives it its name once it is whole. Its words: the folder,
/// the hidden name, the new name, the kind, how many ignored names follow, those names and
/// then the names to pack. It first says how many entries there are. Only GNU tar takes its
/// list apart by zero bytes; `zip` and other tars would read a name with a line break as two,
/// and pack a file nobody chose, so they refuse control characters.
const PACK: &str = concat!(
    watched!(),
    r#"h="./$3"; t="./$4"; k=$5; n=$6; a=$3; shift 6; "#,
    r#"p=tar; [ "$k" = zip ] && p=zip; command -v $p >/dev/null || { echo "sluice-missing $p" >&2; exit 127; }; "#,
    r#"set -- "$@" "(" -path /proc; while [ $n -gt 0 ]; do x=$1; shift; set -- "$@" -o -iname "$x"; n=$((n-1)); done; set -- "$@" ")" -prune -o; "#,
    r#"[ -e "$h" ] && exit 6; find "$@" -print >/dev/null || exit 7; "#,
    r#"g=; [ $k = zip ] || { tar --version 2>/dev/null | grep -q GNU && g=1; }; "#,
    r#"[ -n "$g" ] || { x=$(find "$@" -name "*[[:cntrl:]]*" -print | head -n 1); [ -z "$x" ] || exit 8; }; "#,
    cleaned!(),
    r#"echo "sluice-total $(find "$@" -print | wc -l)"; "#,
    r#"if [ $k = zip ]; then find "$@" -print | zip -y -nw "$h" -@ || exit 7; elif [ -n "$g" ]; then find "$@" -print0 | tar -czvf "$h" --no-recursion --null -T -; [ $? -le 1 ] || exit 7; else find "$@" -print | tar -czvf "$h" --no-recursion -T - || exit 7; fi; "#,
    r#"trap "" HUP INT TERM PIPE; if [ -e "$t" ] || [ -L "$t" ]; then exit 10; fi; ln -- "$h" "$t" 2>/dev/null || mv -- "$h" "$t" || exit 7"#
);

impl Connection {
    /// Lists what `archive`, a file of `folder`, holds. The execution ends by itself.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or a path cannot be written safely.
    pub(crate) async fn list_archive(
        self: Arc<Self>,
        archive: &str,
        folder: &str,
        kind: &str,
    ) -> Result<Execution, RemoteError> {
        let mut listing = self.script(LIST, &[archive, folder, kind]).await?;
        listing.input.close();
        Ok(listing)
    }

    /// Unpacks an archive. `words` are those of [`UNPACK`] without its last. The execution
    /// ends early once its input is closed.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or a word cannot be written safely.
    pub(crate) async fn unpack(self: Arc<Self>, words: &[&str]) -> Result<Execution, RemoteError> {
        let words: Vec<&str> = words.iter().copied().chain([LINKS]).collect();
        self.script(UNPACK, &words).await
    }

    /// Packs an archive. `words` are those of [`PACK`]. The execution ends early once its
    /// input is closed.
    ///
    /// # Errors
    ///
    /// Fails if no channel can be opened or a word cannot be written safely.
    pub(crate) async fn pack(self: Arc<Self>, words: &[&str]) -> Result<Execution, RemoteError> {
        self.script(PACK, words).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_shells_read_every_script_as_it_is() {
        for script in [LIST, UNPACK, LINKS, PACK] {
            assert!(!script.contains(['\'', '\\', '!', '\n']), "{script}");
        }
    }

    #[test]
    fn the_scripts_end_with_the_codes_that_are_read() {
        for code in [CHANGED, CONTROL, OUTSIDE, TAKEN] {
            assert!(UNPACK.contains(&format!("exit {code}")), "{code}");
        }
        for code in [CONTROL, TAKEN] {
            assert!(PACK.contains(&format!("exit {code}")), "{code}");
        }
        for script in [LIST, UNPACK, PACK] {
            assert!(script.contains(&format!("exit {MISSING}")));
            assert!(script.contains(MISSING_PROGRAM));
        }
        assert!(UNPACK.contains(LINK_OUTSIDE));
    }
}
