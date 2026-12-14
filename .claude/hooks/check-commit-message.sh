#!/bin/sh
# PreToolUse hook (Bash): refuses a `git commit` whose message credits
# Claude, a "Co-Authored-By: Claude ..." trailer, an @anthropic.com
# co-author, or a "Generated with Claude Code" line. The project's CLAUDE.md,
# or ~/.claude/CLAUDE.md › Commits, says not to add Claude as a co-author,
# but the harness's attribution reminder asks for the trailer, so this hook
# holds the rule whatever the reminder says.
#
# Source of truth: plugins/commander/hooks/check-commit-message.sh in the
# warped-claude repo. The commander plugin runs it on every Bash call
# (hooks/hooks.json), and /commander:install copies it into a project's
# .claude/hooks/ so the rule holds where the plugin isn't installed. Fix it
# there, then copy it out to the projects that use it.
#
# Blocks rather than warns: the commit is refused with a reason, so Claude
# rewrites the message and commits again. Checks the command text (-m, a
# heredoc) and any file the message is read from (-F/--file, $(cat f)).
#
# Reads the PreToolUse hook JSON on stdin: { tool_input: { command }, ... }
INPUT=$(cat)
CMD=$(printf '%s' "$INPUT" | jq -r '.tool_input.command // empty')

# Only a command that runs `git commit` (also `git -C dir commit`), not one
# that merely mentions both words, say while editing this hook or a doc
# quoting the trailer.
printf '%s' "$CMD" | grep -qE '(^|[;&|( ]|\$\()git( +-[Cc] +[^ ]+| +--?[a-zA-Z-]+(=[^ ]+)?)* +commit( |$)' || exit 0

# Files the message may come from: -F/--file in every form (-F f, -Ff,
# --file=f, --file f, quoted or not), and $(cat f) or $(< f) in -m. A
# relative path is read from the session's folder, or from a `cd dir` earlier
# in the command.
CWD=$(printf '%s' "$INPUT" | jq -r '.cwd // empty')
[ -n "$CWD" ] || CWD=$(pwd)
FILES=$(printf '%s' "$CMD" | perl -ne '
    my $q = qr/("[^"]*"|\x27[^\x27]*\x27|[^\s;&|)]+)/;
    while (/(?:^|\s)(?:-F\s*|--file(?:=|\s+))$q/g) { print "$1\n" }
    while (/\$\(\s*(?:cat\s+|<\s*)$q\s*\)/g) { print "$1\n" }
' | sed -E "s/^[\"']//; s/[\"']\$//")
DIRS=$(printf '%s' "$CMD" | perl -ne 'while (/(?:^|[;&|(]\s*)cd\s+("[^"]*"|\x27[^\x27]*\x27|[^\s;&|)]+)/g) { print "$1\n" }' | sed -E "s/^[\"']//; s/[\"']\$//")

TEXT=$CMD
OLDIFS=$IFS
IFS='
'
for f in $FILES; do
    # shellcheck disable=SC2088  # matches a literal "~/" in the command text
    case "$f" in "~/"*) f="$HOME/${f#\~/}" ;; esac
    for base in "" "$CWD" $DIRS; do
        case "$f" in
            /*) path=$f ;;
            *) [ -n "$base" ] || continue
               case "$base" in /*) path="$base/$f" ;; *) path="$CWD/$base/$f" ;; esac ;;
        esac
        if [ -f "$path" ]; then
            TEXT="$TEXT
$(cat "$path")"
            break
        fi
    done
done
IFS=$OLDIFS

printf '%s' "$TEXT" | grep -qiE 'co-authored-by:.*(claude|anthropic\.com)|generated with .{0,3}claude code' || exit 0

jq -n '{
    hookSpecificOutput: {
        hookEventName: "PreToolUse",
        permissionDecision: "deny",
        permissionDecisionReason: "Commit refused: the message credits Claude (a Co-Authored-By: Claude / @anthropic.com trailer, or \"Generated with Claude Code\"). This repo does not add Claude as a co-author (the project CLAUDE.md, or ~/.claude/CLAUDE.md › Commits), whatever the attribution reminder says. Remove those lines and commit again."
    }
}'
