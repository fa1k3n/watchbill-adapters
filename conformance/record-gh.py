#!/usr/bin/env python3
"""Records the real gh for the `signed_in` cases of the conformance suites of the GitHub adapter.

Usage: record-gh.py RECORDING.yml

It runs the two calls of `gh auth status`, signed in and signed out, and adds them, with their
cases, to the recording `RECORDING.yml` made before. Nothing else in the file is changed, except the
header, which gains the sentences that say what was done.
Signed in, it runs with a copy of the configuration of the person who records, so the sign-in is
never touched or changed, and the copy is removed when the script ends. Signed out, it runs with an
empty configuration folder of its own and no token in the environment.
The folder of the copy, which `gh` prints, is written `/tmp/gh-config`.
The calls of the other cases were recorded before by a script that made a pull request, which this
one does not.
"""
import atexit, json, os, re, shutil, subprocess, sys, tempfile

OUT = sys.argv[1]
TOKENS = ("GH_TOKEN", "GITHUB_TOKEN", "GH_ENTERPRISE_TOKEN", "GITHUB_ENTERPRISE_TOKEN")
config = tempfile.mkdtemp(prefix="gh-config-")
signedout = tempfile.mkdtemp(prefix="gh-config-")
atexit.register(shutil.rmtree, config, True)
atexit.register(shutil.rmtree, signedout, True)
shutil.copytree(os.environ.get("GH_CONFIG_DIR") or os.path.expanduser("~/.config/gh"), config, dirs_exist_ok=True)


def run(case, folder):
    env = {k: v for k, v in os.environ.items() if k not in TOKENS}
    env["GH_CONFIG_DIR"] = folder
    argv = ["gh", "auth", "status"]
    done = subprocess.run(argv, input=b"", capture_output=True, env=env)
    shown = lambda text: text.replace(folder, "/tmp/gh-config")
    return {"argv": argv, "case": case, "stdin": "", "exit": done.returncode,
            "stdout": shown(done.stdout.decode()), "stderr": shown(done.stderr.decode())}


VERSION = subprocess.run(["gh", "--version"], capture_output=True, text=True, check=True).stdout.splitlines()[0]
calls = [run("signed_in", config), run("not_signed_in", signedout)]
assert calls[0]["exit"] == 0 and calls[1]["exit"] != 0, calls


def q(s):
    return json.dumps(s, ensure_ascii=True)


text = open(OUT).read()
assert "signed_in:" not in text.replace("not_signed_in:", ""), "the recording has the cases of signed_in already"
head = [
    "# The folder of the copy of the configuration, which `gh auth status` prints, is written `/tmp/gh-config`.",
    "# That is the second edit to what `gh` printed.",
    "# The case signed_in of `gh auth status` is run with the copy, signed in, and the case not_signed_in with an empty configuration and no token.",
    "# The two calls of `gh auth status` have the same words, so each names its case.",
    "# The calls of `gh auth status` were recorded with `%s`, which may differ from the version above." % VERSION,
]
cases = ["  signed_in:", "    signed_in: {}", "    not_signed_in: {}"]
for a, b in (
    ("was left out, which is the only edit to what `gh` printed.\n", "was left out. That is the first edit to what `gh` printed.\n" + "\n".join(head) + "\n"),
    ("\n\n# The cases the tool cannot give", "\n" + "\n".join(cases) + "\n\n# The cases the tool cannot give"),
):
    assert text.count(a) == 1, a
    text = text.replace(a, b)
lines = []
for c in calls:
    lines += ["  - argv: [%s]" % ", ".join(q(w) for w in c["argv"]), "    case: " + c["case"],
              "    stdin: " + q(c["stdin"]), "    exit: %d" % c["exit"],
              "    stdout: " + q(c["stdout"]), "    stderr: " + q(c["stderr"])]
open(OUT, "w").write(text.rstrip("\n") + "\n" + "\n".join(lines) + "\n")
print("calls", len(calls), file=sys.stderr)
