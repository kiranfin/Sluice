//! The script that replaces a file as root, and what its exit codes mean.

use crate::RemoteError;

/// Its words: the marker, the target and the name of the temporary file. It follows a link,
/// says what is there, hands out the old content if asked, and on the order `put` writes what
/// follows into a new file beside the target. That file gets owner and rights of the old one
/// while it is empty, is checked through the handle that stays open, so that nobody can swap
/// it for a link unnoticed, and is renamed only if the target is still as it was seen. A
/// sudoers file is checked first, because a broken one locks everybody out of sudo. The old
/// content is padded to its size for a file that has shrunk, which is then told as changed; a
/// file that cannot be read ends the script, so that no padding is ever kept as a version.
pub(super) const WRITE: &str = r#"echo "$1"; echo "$1" >&2; LC_ALL=C; export LC_ALL; t=$(readlink -f -- "$2") || exit 3; seen() { if [ -f "$t" ]; then stat -c "f %s %Y" -- "$t"; elif [ -e "$t" ]; then echo o; else echo n; fi; }; seen; read -r word size rest || exit 0; if [ "$word" = keep ]; then { head -c "$size" -- "$t" || kill $$; head -c "$size" /dev/zero; } 2>/dev/null | head -c "$size"; seen; read -r word size rest || exit 0; fi; [ "$word" = put ] || exit 0; time=${rest%% *}; was=${rest#* }; n=${t%/*}/$3; umask 077; set -C; exec 3>"$n" || exit 4; set +C; gone() { rm -f -- "$n"; }; trap gone 0; trap "exit 1" 1 2 13 15; if [ -f "$t" ]; then cp --attributes-only --preserve=mode,ownership,xattr -- "$t" /proc/self/fd/3 2>/dev/null || { chown "$(stat -c %u:%g -- "$t")" /proc/self/fd/3 && chmod "$(stat -c %a -- "$t")" /proc/self/fd/3; } || exit 9; fi; head -c "$size" >&3 || exit 5; [ "$(stat -L -c %s -- /proc/self/fd/3)" = "$size" ] || exit 5; [ "$time" = - ] || touch -c -m -d "@$time" /proc/self/fd/3 2>/dev/null; [ -h "$n" ] && exit 6; [ "$n" -ef /proc/self/fd/3 ] || exit 6; case "$t" in /etc/sudoers|/etc/sudoers-rs|/etc/sudoers.d/*|/etc/sudoers-rs.d/*) visudo -c -f "$n" >&2 || exit 8;; esac; now=$(seen); [ "$now" = "$was" ] || { echo "changed $now"; exit 0; }; mv -f -- "$n" "$t" || exit 7; trap - 0; echo "done $(seen)""#;

/// Why the script ended with this code, with what it wrote to its error output.
pub(super) fn failed(code: u32, said: &str) -> RemoteError {
    match code {
        5 => RemoteError::Protocol(format!("the content did not arrive whole: {said}")),
        6 => RemoteError::Protocol("the temporary file was swapped".to_owned()),
        8 => RemoteError::BrokenSudoers(said.to_owned()),
        _ => RemoteError::Protocol(said.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_shells_read_the_script_as_it_is() {
        assert!(!WRITE.contains(['\'', '\\', '!', '\n']), "{WRITE}");
    }

    #[test]
    fn a_refused_sudoers_file_is_told_apart() {
        assert!(matches!(
            failed(8, "syntax error"),
            RemoteError::BrokenSudoers(why) if why == "syntax error"
        ));
    }
}
