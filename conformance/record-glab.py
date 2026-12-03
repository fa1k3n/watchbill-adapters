#!/usr/bin/env python3
"""Records the real glab for the conformance suites of the GitLab adapter.

Usage: record-glab.py OUT.yml
       record-glab.py --signed-in RECORDING.yml

It runs each call of each operation for real, against a project of its own, and writes what
`glab` answered. It writes `cases:` and `cannot:` to match, and nothing by hand into `calls:`.
The project's path is the owner's own, so it is given by the environment and never written:
every call and answer has it replaced by `example/trial` (its URL-encoded form by
`example%2Ftrial`, its two parts by `example` and `trial`), in the same way everywhere.
The owner's profile name, if `glab` prints one, is left out. Nothing else is changed.
The path of the project and its two parts are replaced as plain substrings, so a group or name
that is a common word would rewrite other text as well.
The copy of the configuration that holds the token is removed when the script ends (at exit), whether the run
succeeds or not. The script leaves the draft merge request it made open: the person closes it.

The second form records only the three calls of `glab auth status --hostname gitlab.com`, signed in,
signed out and unreachable, and adds them, with their cases, to a recording made before that has none
of them. It needs no project.
Signed in, it runs with a copy of the configuration. Signed out, it runs with an empty configuration
folder of its own and no token, so the person's own sign-in is never touched or changed.
Unreachable, it runs with the copy, signed in, and a proxy that cannot be reached.
The full form records these three calls too.
The login that `glab auth status` prints after `as` is replaced by `example`.

The project must hold already, made by the person who records:
  GL_PROJECT   the path of the project, group/name
  GL_CLONE     a clone of it, with the branch rec-draft pushed and no change for it yet
  GL_ISSUE     the number of an issue whose text is the ISSUE_TEXT below
  GL_GREEN, GL_RED, GL_PENDING, GL_SKIPPED
               the numbers of four changes (draft merge requests) from the branches rec-green,
               rec-red, rec-pending and rec-skipped, whose pipelines are success, failed, pending
               and skipped, with the text CHANGE_TEXT below, % standing for the word green, red,
               pending or skipped
  GL_PROFILE   (optional) the profile name to leave out
"""
import atexit, json, os, re, shutil, subprocess, sys, tempfile, time

ONLY = sys.argv[1] == "--signed-in"
OUT = sys.argv[-1]
HOST = "gitlab.com"
# The second form needs no project: asking who is signed in names none.
PROJECT = os.environ["GL_PROJECT"] if not ONLY else "example/trial"
CLONE = os.environ["GL_CLONE"] if not ONLY else "."
ISSUE, GREEN, RED, PENDING, SKIPPED = (os.environ[k] if not ONLY else "0" for k in ("GL_ISSUE", "GL_GREEN", "GL_RED", "GL_PENDING", "GL_SKIPPED"))
PROFILE = os.environ.get("GL_PROFILE", "")
SHOWN = "example/trial"
GONE = "wb-recording-no-such-group/no-such-project"
BAD = "not-a-repository"
DESCRIPTION = "The description of the new change.\n"
ISSUE_TEXT = "This issue is for the recording of the GitLab adapter."
CHANGE_TEXT = "This change is for the recording of the GitLab adapter (%s)."

group, name = PROJECT.split("/")
REPLACE = [
    (PROJECT.replace("/", "%2F"), SHOWN.replace("/", "%2F")),
    (PROJECT, SHOWN),
    (group, "example"),
    (name, "trial"),
]
if PROFILE:
    REPLACE += [(" (%s)" % PROFILE, ""), (PROFILE, "")]

# A copy of the configuration, so the failed creations leave their recovery files there and not
# in the person's own. It holds the sign-in, so it is deleted at the end.
config = tempfile.mkdtemp(prefix="glab-config-")
signedout = tempfile.mkdtemp(prefix="glab-config-")
REPLACE.append((config, "/tmp/glab-config"))
REPLACE.append((signedout, "/tmp/glab-config"))
# Removed when the script ends, whether the run succeeds or not.
atexit.register(shutil.rmtree, config, True)
atexit.register(shutil.rmtree, signedout, True)
shutil.copytree(os.path.expanduser("~/.config/glab-cli"), config, dirs_exist_ok=True)


VERSION = re.search(r"\d+\.\d+\.\d+", subprocess.run(["glab", "--version"], capture_output=True, text=True, check=True).stdout).group(0)


def shown(text):
    text = re.sub(r"(Logged in to gitlab\.com as )\S+", r"\1example", text)
    # `glab` wraps its error messages at a hyphen, so a name may be split by a line break and its padding.
    for a, b in REPLACE:
        text = re.sub(re.escape(a).replace("\\-", "-(?:[ ]*\\n[ ]*)?"), lambda _: b, text)
    return text


def env_of(mode):
    env = dict(os.environ)
    for k in ("GITLAB_TOKEN", "GITLAB_ACCESS_TOKEN", "GITLAB_API_TOKEN", "OAUTH_TOKEN"):
        env.pop(k, None)
    env["GLAB_CONFIG_DIR"] = config
    env["GLAB_CHECK_UPDATE"] = "false"
    if mode == "nosignin":
        # Signed out for `glab auth status`: an empty configuration folder of its own, and no token at all.
        # It is not the folder of the calls before, which `glab` may have written to.
        empty = tempfile.mkdtemp(prefix="glab-config-")
        REPLACE.append((empty, "/tmp/glab-config"))
        atexit.register(shutil.rmtree, empty, True)
        env["GLAB_CONFIG_DIR"] = empty
    if mode == "signedout":
        # A token gitlab.com does not accept, and a configuration without a sign-in.
        env["GLAB_CONFIG_DIR"] = signedout
        env["GITLAB_TOKEN"] = "not-a-token"
    if mode == "unreachable":
        # A proxy nothing listens at. A list of hosts that need no proxy would let the call through.
        env.pop("NO_PROXY", None)
        env.pop("no_proxy", None)
        env["HTTPS_PROXY"] = env["https_proxy"] = "http://127.0.0.1:1"
    return env


calls = []


def run(argv, stdin="", mode="normal", cwd=CLONE, case=None):
    done = subprocess.run(argv, input=stdin.encode(), capture_output=True, env=env_of(mode), cwd=cwd)
    calls.append({"argv": [shown(w) for w in argv], "stdin": stdin, "exit": done.returncode,
                  "stdout": shown(done.stdout.decode()), "stderr": shown(done.stderr.decode()), "case": case})
    return calls[-1]


def signed_in_calls():
    # The same words are run twice, so each call names the case it answers.
    argv = ["glab", "auth", "status", "--hostname", HOST]
    signed = run(argv, case="signed_in")
    out = run(argv, mode="nosignin", case="not_signed_in")
    unreached = run(argv, mode="unreachable", case="unreachable")
    assert signed["exit"] == 0 and out["exit"] != 0, (signed, out)
    assert unreached["exit"] != 0 and "127.0.0.1:1" in unreached["stdout"] + unreached["stderr"], unreached


def q(s):
    return json.dumps(s, ensure_ascii=True)


def call_lines(c):
    lines = ["  - argv: [%s]" % ", ".join(q(w) for w in c["argv"])]
    if c["case"]:
        lines.append("    case: " + c["case"])
    lines += ["    stdin: " + q(c["stdin"]), "    exit: %d" % c["exit"],
              "    stdout: " + q(c["stdout"]), "    stderr: " + q(c["stderr"])]
    return lines


SIGNED_IN_HEAD = [
    "# The login that `glab auth status` prints after `as` is replaced by `example`.",
    "# The folder of the copy of the configuration, in the output of `glab auth status`, is written `/tmp/glab-config` too.",
    "# Of `glab auth status`, the case signed_in is run with the copy, signed in,",
    "# the case not_signed_in with an empty configuration and no token,",
    "# and the case unreachable with the copy, signed in, and a proxy that cannot be reached.",
    "# The three calls of `glab auth status` have the same words, so each names its case.",
]
SIGNED_IN_CASES = ["  signed_in:", "    signed_in: {}", "    not_signed_in: {}", "    unreachable: {}"]

if ONLY:
    # Adds the cases of `signed_in` to a recording made before, and nothing else.
    signed_in_calls()
    text = open(OUT).read()
    assert "signed_in:" not in text.replace("not_signed_in:", ""), "the recording has the cases of signed_in already"
    for a, b in (("# No other edit was made.\n", "\n".join(SIGNED_IN_HEAD + ["# The calls of `glab auth status` were recorded with `glab %s`, which may differ from the version above." % VERSION]) + "\n# No other edit was made.\n"),
                 ("  repository: ", "  host: %s\n  repository: " % HOST),
                 ("\n\n# The cases the tool cannot give", "\n" + "\n".join(SIGNED_IN_CASES) + "\n\n# The cases the tool cannot give")):
        assert text.count(a) == 1, a
        text = text.replace(a, b)
    text = text.rstrip("\n") + "\n" + "\n".join(l for c in calls for l in call_lines(c)) + "\n"
    open(OUT, "w").write(text)
    print("calls", len(calls), file=sys.stderr)
    sys.exit(0)


R = PROJECT
cases = {}


def case(op, name, **kw):
    cases.setdefault(op, {})[name] = kw


# The states of the four changes are checked, not assumed.
for num, want in ((GREEN, "success"), (RED, "failed"), (PENDING, "pending"), (SKIPPED, "skipped")):
    got = run(["glab", "mr", "view", num, "-R", R, "--output", "json", "--jq", "{status: .head_pipeline.status}"])
    calls.pop()
    assert json.loads(got["stdout"]) == {"status": want}, (num, got["stdout"], want)


def view(kind, num, mode="normal", repo=R, field=False, comments=False):
    argv = ["glab", kind, "view", num, "-R", repo]
    if field:
        argv += ["--output", "json", "--jq", ".description"]
    if comments:
        argv += ["--comments"]
    return run(argv, mode=mode)


BOTH = {
    "issue_text": ("issue", ISSUE, ISSUE_TEXT, True),
    "issue_address": ("issue", ISSUE, None, False),
    "change_text": ("mr", GREEN, CHANGE_TEXT % "green", True),
    "change_address": ("mr", GREEN, None, False),
}
for op, (kind, num, text, field) in BOTH.items():
    key = "issue" if kind == "issue" else "change"
    good = {key: num}
    if text:
        good["text"] = text
    case(op, "good", **good)
    for repo, mode, n in ((R, "normal", num), (R, "normal", "9999"), (R, "signedout", "998"),
                          (R, "unreachable", "997"), (BAD, "normal", num)):
        name = {num: "good", "9999": "not_found", "998": "not_signed_in", "997": "unreachable"}.get(n, "refused")
        if repo == BAD:
            name = "refused"
        if name == "good":
            pass
        elif name == "refused":
            case(op, name, **{key: n, "values": {"repository": BAD}})
        else:
            case(op, name, **{key: n})
        view(kind, n, mode=mode, repo=repo, field=field)
        if not field:
            view(kind, n, mode=mode, repo=repo, comments=True)


def of_branch(branch, mode="normal", repo=R):
    return run(["glab", "mr", "list", "-R", repo, "--source-branch", branch, "--output", "json", "--jq", ".[].iid"], mode=mode)


case("change_of_branch", "one", branch="rec-green", number=GREEN)
of_branch("rec-green")
case("change_of_branch", "none", branch="rec-without-change")
of_branch("rec-without-change")
case("change_of_branch", "not_found", branch="rec-green", values={"repository": GONE})
of_branch("rec-green", repo=GONE)
case("change_of_branch", "not_signed_in", branch="rec-signed-out")
of_branch("rec-signed-out", mode="signedout")
case("change_of_branch", "unreachable", branch="rec-unreachable")
of_branch("rec-unreachable", mode="unreachable")
case("change_of_branch", "refused", branch="rec-green", values={"repository": BAD})
of_branch("rec-green", repo=BAD)


def draft(branch, mode="normal", repo=R):
    return run(["glab", "mr", "create", "-R", repo, "--source-branch", branch, "--draft", "--fill",
                "--push=false", "--yes", "--description-file", "-"], stdin=DESCRIPTION, mode=mode)


case("draft_change", "not_found", branch="rec-draft", values={"repository": GONE})
draft("rec-draft", repo=GONE)
case("draft_change", "not_signed_in", branch="rec-signed-out")
draft("rec-signed-out", mode="signedout")
case("draft_change", "unreachable", branch="rec-unreachable")
draft("rec-unreachable", mode="unreachable")
case("draft_change", "refused", branch="rec-draft", values={"repository": BAD})
draft("rec-draft", repo=BAD)


def checks(num, mode="normal", repo=R):
    return run(["glab", "mr", "view", num, "-R", repo, "--output", "json", "--jq", "{status: .head_pipeline.status}"], mode=mode)


case("change_checks", "green", change=GREEN)
checks(GREEN)
case("change_checks", "red", change=RED)
checks(RED)
case("change_checks", "pending", change=PENDING)
checks(PENDING)
case("change_checks", "skipped", change=SKIPPED)
checks(SKIPPED)
case("change_checks", "not_found", change="9999")
checks("9999")
case("change_checks", "not_signed_in", change="998")
checks("998", mode="signedout")
case("change_checks", "unreachable", change="997")
checks("997", mode="unreachable")
case("change_checks", "refused", change=GREEN, values={"repository": BAD})
checks(GREEN, repo=BAD)

signed_in_calls()

# The one call that makes something, last: a draft merge request of the branch rec-draft.
case("draft_change", "good", branch="rec-draft")
made = draft("rec-draft")
assert made["exit"] == 0, made
print("drafted change", made["stdout"].strip().rsplit("/", 1)[1], file=sys.stderr)


order = ["issue_text", "issue_address", "change_text", "change_address", "change_of_branch", "draft_change", "change_checks"]
reasons = {
    "no_access": "The tool answers not found, never forbidden, for a project the account cannot see.",
    "rate_limited": "The limit cannot be used up on purpose.",
}
head = [
    "# The recorded answers of `glab`, the GitLab CLI, made by running the real tool against a project of its own.",
    "# A script ran each call and recorded what `glab` answered.",
    "# The `cases:` and `cannot:` tables are written to match those calls.",
    "# It was recorded with `glab %s`, signed in to gitlab.com. The version is that of `glab --version`, noted when recording." % VERSION,
    "# The edits to what `glab` printed are these.",
    "# The path of the project, and its two parts, are replaced by `example/trial`, `example` and `trial`,",
    "# in the same way in every call and answer, and its URL-encoded form by `example%2Ftrial`.",
    "# The folder of a configuration the script made, in a message about a recovery file, is written `/tmp/glab-config`.",
    "# Where `glab` broke a line of a message inside the path, the break is gone with the path.",
    "# The profile name that `glab` may print after the login is left out; it printed none.",
] + SIGNED_IN_HEAD + [
    "# No other edit was made.",
    "# Of the operations, every case but not_signed_in is run with a copy of the configuration, which is signed in.",
    "# The case not_signed_in of an operation is run with a token that gitlab.com does not accept, and an empty configuration.",
    "# `glab` with no token at all is answered not found for a private project, as for one that does not exist.",
    "# The case unreachable of an operation is run with the copy and a proxy that cannot be reached.",
    "values:",
    "  host: " + HOST,
    "  repository: " + SHOWN,
    "",
    "cases:",
]
lines = list(head)
for op in order:
    lines.append("  %s:" % op)
    for name, kw in cases[op].items():
        parts = []
        for k, v in kw.items():
            if k == "values":
                parts.append("values: {%s}" % ", ".join("%s: %s" % (a, b if b not in (R,) else SHOWN) for a, b in v.items()))
            else:
                parts.append("%s: %s" % (k, q(v)))
        lines.append("    %s: {%s}" % (name, ", ".join(parts)))
lines += SIGNED_IN_CASES
lines += ["", "# The cases the tool cannot give, each with the reason. They are skipped, not failed.", "cannot:"]
for op in order:
    lines.append("  %s:" % op)
    for word, why in reasons.items():
        if op == "draft_change" and word == "no_access":
            why = "A change cannot be made in a project of someone else to try it, and the tool answers not found for a project the account cannot see."
        lines.append("    %s: %s" % (word, q(why)))
lines += ["", "calls:"]
for c in calls:
    lines += call_lines(c)
open(OUT, "w").write("\n".join(lines) + "\n")
print("calls", len(calls), file=sys.stderr)
