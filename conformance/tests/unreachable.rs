//! A refused certificate and a timeout are `unreachable`, in `signed_in` and in every operation (#39).
//!
//! The words of each `Printed` are the standard error that `gh version 2.104.0` and `glab 1.131.0` printed.
//! They were seen on 2026-12-03, against local proxies that sent nothing on.
//! They are test data of this file, not recordings of the repository.
//! The tool ran with a copy of its configuration, in which every token and login was made up.
//! The folder of that copy is written `/tmp/gh-config` or `/tmp/glab-config`.
//! The repository `example/trial` is made up.
//! Every run ended with exit status 1.
//! `gh` printed the same words for every operation.
//! `glab` words each operation in its own way, and breaks the lines of its `ERROR` block where they grow long.
//! A break can fall inside `context deadline exceeded`, inside `TLS handshake timeout` and inside the words of a certificate.
//! Of a certificate of another name, only `signed_in`, `issue_text` and `change_checks` were run.
//!
//! The proxies:
//! `SELF_SIGNED` opened the tunnel and showed a certificate that nothing trusts.
//! `EXPIRED` showed such a certificate that had also run out.
//! `OTHER_NAME` showed a certificate that was trusted for this run, but made for another host.
//! `SILENT` accepted and never answered.
//! `TUNNEL` opened the tunnel and then fell silent.

mod common;

use common::{conform, crate_folder};
use conformance::adapter::{load, Adapter};
use conformance::interface::ErrorWord;
use conformance::run::{word_of_failure, Outcome};

/// What a tool printed on standard error against one proxy, each text as YAML holds it between double quotes.
struct Printed {
    signed_in: &'static str,
    /// Each operation that was run, with its words. For an address they are those of its first list.
    operations: &'static [(&'static str, &'static str)],
}

const GH_SELF_SIGNED: Printed = Printed {
    signed_in: r#"github.com\n  X Failed to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - The token in /tmp/gh-config/hosts.yml is invalid.\n  - To re-authenticate, run: gh auth login -h github.com\n  - To forget about this account, run: gh auth logout -h github.com -u example\n  - Error: Get \"https://api.github.com/\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
    operations: &[
        (
            "issue_text",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "issue_address",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "change_text",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "change_address",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "change_of_branch",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "draft_change",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
        (
            "change_checks",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n"#,
        ),
    ],
};

const GH_EXPIRED: Printed = Printed {
    signed_in: r#"github.com\n  X Failed to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - The token in /tmp/gh-config/hosts.yml is invalid.\n  - To re-authenticate, run: gh auth login -h github.com\n  - To forget about this account, run: gh auth logout -h github.com -u example\n  - Error: Get \"https://api.github.com/\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
    operations: &[
        (
            "issue_text",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "issue_address",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "change_text",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "change_address",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "change_of_branch",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "draft_change",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
        (
            "change_checks",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n"#,
        ),
    ],
};

const GH_OTHER_NAME: Printed = Printed {
    signed_in: r#"github.com\n  X Failed to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - The token in /tmp/gh-config/hosts.yml is invalid.\n  - To re-authenticate, run: gh auth login -h github.com\n  - To forget about this account, run: gh auth logout -h github.com -u example\n  - Error: Get \"https://api.github.com/\": tls: failed to verify certificate: x509: certificate is valid for other.invalid, not api.github.com\n"#,
    operations: &[
        (
            "issue_text",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate is valid for other.invalid, not api.github.com\n"#,
        ),
        (
            "change_checks",
            r#"Post \"https://api.github.com/graphql\": tls: failed to verify certificate: x509: certificate is valid for other.invalid, not api.github.com\n"#,
        ),
    ],
};

const GH_SILENT: Printed = Printed {
    signed_in: r#"github.com\n  X Timeout trying to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - Error: Get \"https://api.github.com/\": context deadline exceeded\n"#,
    operations: &[
        (
            "issue_text",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "issue_address",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "change_text",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "change_address",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "change_of_branch",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "draft_change",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
        (
            "change_checks",
            r#"Post \"https://api.github.com/graphql\": context deadline exceeded\n"#,
        ),
    ],
};

const GH_TUNNEL: Printed = Printed {
    signed_in: r#"github.com\n  X Timeout trying to log in to github.com account example (/tmp/gh-config/hosts.yml)\n  - Active account: true\n  - Error: Get \"https://api.github.com/\": net/http: TLS handshake timeout\n"#,
    operations: &[
        (
            "issue_text",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "issue_address",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "change_text",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "change_address",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "change_of_branch",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "draft_change",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
        (
            "change_checks",
            r#"Post \"https://api.github.com/graphql\": net/http: TLS handshake timeout\n"#,
        ),
    ],
};

const GLAB_SELF_SIGNED: Printed = Printed {
    signed_in: r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": tls: failed to verify certificate: x509: certificate signed by unknown authority\n  ✓ Git operations for gitlab.com configured to use https protocol.\n  ✓ API calls for gitlab.com are made over https protocol.\n  ✓ REST API Endpoint: https://gitlab.com/api/v4/\n  ✓ GraphQL Endpoint: https://gitlab.com/api/graphql/\n  ✓ Token found in configuration file (plaintext): **************************\n  ! To store this token more securely, run glab auth login --hostname gitlab.com to move it into the operating system keyring.\n          \n   ERROR  \n          \n                                                                                                                      \n  x could not authenticate to one or more of the configured GitLab instances.                                         \n\n"#,
    operations: &[
        (
            "issue_text",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": tls: failed to verify certificate: x509:         \n  certificate signed by unknown authority.                                                                            \n\n"#,
        ),
        (
            "issue_address",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": tls: failed to verify certificate: x509:         \n  certificate signed by unknown authority.                                                                            \n\n"#,
        ),
        (
            "change_text",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": tls: failed to verify certificate: x509: certificate signed by unknown      \n  authority.                                                                                                          \n\n"#,
        ),
        (
            "change_address",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1\": tls:      \n  failed to verify certificate: x509: certificate signed by unknown authority.                                        \n\n"#,
        ),
        (
            "change_of_branch",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests?page=1&per_page=30&source_branch=trial-      \n  branch&state=opened\": tls: failed to verify certificate: x509: certificate signed by unknown authority.             \n\n"#,
        ),
        (
            "draft_change",
            r#"Failed to create merge request. Created recovery file: /tmp/glab-config/recover/example/trial/mr.json\nRun the command again with the '--recover' option to retry.\n          \n   ERROR  \n          \n  1 error occurred:                                                                                                   \n      * example/trial: Get                                                                                            \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial?license=true&with_custom_attributes=true\": tls: failed to verify\n  certificate: x509: certificate signed by unknown authority                                                          \n                                                                                                                      \n  .                                                                                                                   \n\n"#,
        ),
        (
            "change_checks",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": tls: failed to verify certificate: x509: certificate signed by unknown      \n  authority.                                                                                                          \n\n"#,
        ),
    ],
};

const GLAB_EXPIRED: Printed = Printed {
    signed_in: r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z\n  ✓ Git operations for gitlab.com configured to use https protocol.\n  ✓ API calls for gitlab.com are made over https protocol.\n  ✓ REST API Endpoint: https://gitlab.com/api/v4/\n  ✓ GraphQL Endpoint: https://gitlab.com/api/graphql/\n  ✓ Token found in configuration file (plaintext): **************************\n  ! To store this token more securely, run glab auth login --hostname gitlab.com to move it into the operating system keyring.\n          \n   ERROR  \n          \n                                                                                                                      \n  x could not authenticate to one or more of the configured GitLab instances.                                         \n\n"#,
    operations: &[
        (
            "issue_text",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": tls: failed to verify certificate: x509:         \n  certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.  \n\n"#,
        ),
        (
            "issue_address",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": tls: failed to verify certificate: x509:         \n  certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.  \n\n"#,
        ),
        (
            "change_text",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": tls: failed to verify certificate: x509: certificate has expired or is not  \n  yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.                                    \n\n"#,
        ),
        (
            "change_address",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1\": tls:      \n  failed to verify certificate: x509: certificate has expired or is not yet valid: current time 2026-12-              \n  03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.                                                                    \n\n"#,
        ),
        (
            "change_of_branch",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests?page=1&per_page=30&source_branch=trial-      \n  branch&state=opened\": tls: failed to verify certificate: x509: certificate has expired or is not yet valid: current \n  time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.                                                       \n\n"#,
        ),
        (
            "draft_change",
            r#"Failed to create merge request. Created recovery file: /tmp/glab-config/recover/example/trial/mr.json\nRun the command again with the '--recover' option to retry.\n          \n   ERROR  \n          \n  1 error occurred:                                                                                                   \n      * example/trial: Get                                                                                            \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial?license=true&with_custom_attributes=true\": tls: failed to verify\n  certificate: x509: certificate has expired or is not yet valid: current time 2026-12-03T20:01:44+01:00 is after     \n  2020-01-02T00:00:00Z                                                                                                \n                                                                                                                      \n  .                                                                                                                   \n\n"#,
        ),
        (
            "change_checks",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": tls: failed to verify certificate: x509: certificate has expired or is not  \n  yet valid: current time 2026-12-03T20:01:44+01:00 is after 2020-01-02T00:00:00Z.                                    \n\n"#,
        ),
    ],
};

const GLAB_OTHER_NAME: Printed = Printed {
    signed_in: r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": tls: failed to verify certificate: x509: certificate is valid for other.invalid, not gitlab.com\n  ✓ Git operations for gitlab.com configured to use https protocol.\n  ✓ API calls for gitlab.com are made over https protocol.\n  ✓ REST API Endpoint: https://gitlab.com/api/v4/\n  ✓ GraphQL Endpoint: https://gitlab.com/api/graphql/\n  ✓ Token found in configuration file (plaintext): **************************\n  ! To store this token more securely, run glab auth login --hostname gitlab.com to move it into the operating system keyring.\n          \n   ERROR  \n          \n                                                                                                                      \n  x could not authenticate to one or more of the configured GitLab instances.                                         \n\n"#,
    operations: &[
        (
            "issue_text",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": tls: failed to verify certificate: x509:         \n  certificate is valid for other.invalid, not gitlab.com.                                                             \n\n"#,
        ),
        (
            "change_checks",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": tls: failed to verify certificate: x509: certificate is valid for           \n  other.invalid, not gitlab.com.                                                                                      \n\n"#,
        ),
    ],
};

const GLAB_SILENT: Printed = Printed {
    signed_in: r#"gitlab.com\n  x gitlab.com: API call failed: context deadline exceeded\n  ✓ Git operations for gitlab.com configured to use https protocol.\n  ✓ API calls for gitlab.com are made over https protocol.\n  ✓ REST API Endpoint: https://gitlab.com/api/v4/\n  ✓ GraphQL Endpoint: https://gitlab.com/api/graphql/\n  ✓ Token found in configuration file (plaintext): **************************\n  ! To store this token more securely, run glab auth login --hostname gitlab.com to move it into the operating system keyring.\n          \n   ERROR  \n          \n                                                                                                                      \n  x could not authenticate to one or more of the configured GitLab instances.                                         \n\n"#,
    operations: &[
        (
            "issue_text",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": context deadline exceeded.                       \n\n"#,
        ),
        (
            "issue_address",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": context deadline exceeded.                       \n\n"#,
        ),
        (
            "change_text",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": context deadline exceeded.                                                  \n\n"#,
        ),
        (
            "change_address",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1\": context   \n  deadline exceeded.                                                                                                  \n\n"#,
        ),
        (
            "change_of_branch",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests?page=1&per_page=30&source_branch=trial-      \n  branch&state=opened\": context deadline exceeded.                                                                    \n\n"#,
        ),
        (
            "draft_change",
            r#"Failed to create merge request. Created recovery file: /tmp/glab-config/recover/example/trial/mr.json\nRun the command again with the '--recover' option to retry.\n          \n   ERROR  \n          \n  1 error occurred:                                                                                                   \n      * example/trial: Get                                                                                            \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial?license=true&with_custom_attributes=true\": context deadline     \n  exceeded                                                                                                            \n                                                                                                                      \n  .                                                                                                                   \n\n"#,
        ),
        (
            "change_checks",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": context deadline exceeded.                                                  \n\n"#,
        ),
    ],
};

const GLAB_TUNNEL: Printed = Printed {
    signed_in: r#"gitlab.com\n  x gitlab.com: API call failed: Get \"https://gitlab.com/api/v4/user\": net/http: TLS handshake timeout\n  ✓ Git operations for gitlab.com configured to use https protocol.\n  ✓ API calls for gitlab.com are made over https protocol.\n  ✓ REST API Endpoint: https://gitlab.com/api/v4/\n  ✓ GraphQL Endpoint: https://gitlab.com/api/graphql/\n  ✓ Token found in configuration file (plaintext): **************************\n  ! To store this token more securely, run glab auth login --hostname gitlab.com to move it into the operating system keyring.\n          \n   ERROR  \n          \n                                                                                                                      \n  x could not authenticate to one or more of the configured GitLab instances.                                         \n\n"#,
    operations: &[
        (
            "issue_text",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": net/http: TLS handshake timeout.                 \n\n"#,
        ),
        (
            "issue_address",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/issues/1\": net/http: TLS handshake timeout.                 \n\n"#,
        ),
        (
            "change_text",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": net/http: TLS handshake timeout.                                            \n\n"#,
        ),
        (
            "change_address",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1\": net/http: \n  TLS handshake timeout.                                                                                              \n\n"#,
        ),
        (
            "change_of_branch",
            r#"          \n   ERROR  \n          \n  Get \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests?page=1&per_page=30&source_branch=trial-      \n  branch&state=opened\": net/http: TLS handshake timeout.                                                              \n\n"#,
        ),
        (
            "draft_change",
            r#"Failed to create merge request. Created recovery file: /tmp/glab-config/recover/example/trial/mr.json\nRun the command again with the '--recover' option to retry.\n          \n   ERROR  \n          \n  1 error occurred:                                                                                                   \n      * example/trial: Get                                                                                            \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial?license=true&with_custom_attributes=true\": net/http: TLS        \n  handshake timeout                                                                                                   \n                                                                                                                      \n  .                                                                                                                   \n\n"#,
        ),
        (
            "change_checks",
            r#"          \n   ERROR  \n          \n  failed to get merge request 1: Get                                                                                  \n  \"https://gitlab.com/api/v4/projects/example%2Ftrial/merge_requests/1?include_diverged_commits_count=true&include_reb\n  ase_in_progress=true&render_html=true\": net/http: TLS handshake timeout.                                            \n\n"#,
        ),
    ],
};

/// The operations of the three kinds.
const OPERATIONS: [(&str, &str); 7] = [
    ("tracker", "issue_text"),
    ("tracker", "issue_address"),
    ("change", "change_text"),
    ("change", "change_address"),
    ("change", "change_of_branch"),
    ("change", "draft_change"),
    ("ci", "change_checks"),
];

/// The operation whose recorded call begins with the words `argv`, as the recordings write them.
fn operation_of(argv: &str) -> &'static str {
    if argv.contains("\"list\"") {
        "change_of_branch"
    } else if argv.contains("\"create\"") {
        "draft_change"
    } else if argv.contains("\"checks\"") || argv.contains("head_pipeline") {
        "change_checks"
    } else {
        match (argv.contains("\"issue\""), argv.contains("\"--jq\"")) {
            (true, true) => "issue_text",
            (true, false) => "issue_address",
            (false, true) => "change_text",
            (false, false) => "change_address",
        }
    }
}

fn read(path: std::path::PathBuf) -> String {
    std::fs::read_to_string(&path).expect("the file could not be read")
}

/// The call `call` of a recording with `stderr` in the place of its standard error.
fn with_stderr(call: &str, stderr: &str) -> String {
    let start = call.find("    stderr: ").expect("the call has no stderr");
    let end = start + call[start..].find('\n').unwrap_or(call.len() - start);
    format!("{}    stderr: \"{}\"{}", &call[..start], stderr, &call[end..])
}

/// `conform` on the adapter `adapter` of the package, against its tool's recording with the words of
/// `printed` in the place of those of the unreachable cases: of `signed_in`, or of the operations.
fn run_printed(adapter: &str, tool: &str, printed: &Printed, signed_in: bool) -> common::Ran {
    let file = format!("adapters/{}.yml", adapter);
    let recording = read(crate_folder().join(format!("recordings/{}.yml", tool)));
    let mark = "\n  - argv: ";
    let mut replaced = Vec::new();
    let calls: Vec<String> = recording
        .split(mark)
        .map(|call| {
            // The calls of a host that is not reached are those recorded with a refused proxy.
            let of_signed_in = call.contains("    case: unreachable\n");
            if !call.contains("proxyconnect") || of_signed_in != signed_in {
                return call.to_string();
            }
            if signed_in {
                replaced.push("signed_in");
                return with_stderr(call, printed.signed_in);
            }
            let operation = operation_of(call.lines().next().unwrap_or_default());
            match printed.operations.iter().find(|(name, _)| *name == operation) {
                Some((_, stderr)) => {
                    replaced.push(operation);
                    with_stderr(call, stderr)
                }
                None => call.to_string(),
            }
        })
        .collect();
    // Each text is put in a call, or the test would pass on the recorded words.
    replaced.sort_unstable();
    replaced.dedup();
    let wanted = if signed_in { 1 } else { printed.operations.len() };
    assert_eq!(replaced.len(), wanted, "{:?}", replaced);
    let folder = common::folder("unreachable");
    folder.write(&file, &read(crate_folder().join("..").join(&file)));
    folder.write(&format!("recordings/{}.yml", tool), &calls.join(mark));
    conform(&folder.path, &["--recordings", "recordings", &file])
}

/// Holds each line of `wanted` to be among those of `ran`, and nothing to have failed.
fn assert_lines(ran: &common::Ran, wanted: &[String]) {
    let missing: Vec<&String> = wanted.iter().filter(|line| !ran.lines.contains(line)).collect();
    let failed: Vec<&String> = ran.lines.iter().filter(|line| line.starts_with("FAILED")).collect();
    assert!(
        missing.is_empty() && ran.status == 0,
        "missing {:#?}\nfailed {:#?}\n{}",
        missing,
        failed,
        ran.errors
    );
}

fn assert_signed_in_unreachable(adapter: &str, tool: &str, printed: &Printed) {
    let ran = run_printed(adapter, tool, printed, true);
    assert_lines(
        &ran,
        &[format!("ok adapters/{}.yml {} signed_in unreachable", adapter, tool)],
    );
}

fn assert_operations_unreachable(adapter: &str, tool: &str, printed: &Printed) {
    let ran = run_printed(adapter, tool, printed, false);
    let wanted: Vec<String> = OPERATIONS
        .iter()
        .filter(|(_, operation)| printed.operations.iter().any(|(name, _)| name == operation))
        .map(|(kind, operation)| format!("ok adapters/{}.yml {} {} unreachable", adapter, kind, operation))
        .collect();
    assert_eq!(wanted.len(), printed.operations.len());
    assert_lines(&ran, &wanted);
}

/// One module to each proxy of each tool: the case of `signed_in`, and the cases of the operations.
macro_rules! against {
    ($module:ident, $adapter:literal, $tool:literal, $printed:ident) => {
        mod $module {
            #[test]
            fn test_signed_in_is_unreachable() {
                super::assert_signed_in_unreachable($adapter, $tool, &super::$printed);
            }

            #[test]
            fn test_the_operations_are_unreachable() {
                super::assert_operations_unreachable($adapter, $tool, &super::$printed);
            }
        }
    };
}

against!(gh_self_signed_certificate, "github", "gh", GH_SELF_SIGNED);
against!(gh_expired_certificate, "github", "gh", GH_EXPIRED);
against!(gh_certificate_of_another_name, "github", "gh", GH_OTHER_NAME);
against!(gh_silent_proxy, "github", "gh", GH_SILENT);
against!(gh_silent_tunnel, "github", "gh", GH_TUNNEL);
against!(glab_self_signed_certificate, "gitlab", "glab", GLAB_SELF_SIGNED);
against!(glab_expired_certificate, "gitlab", "glab", GLAB_EXPIRED);
against!(glab_certificate_of_another_name, "gitlab", "glab", GLAB_OTHER_NAME);
against!(glab_silent_proxy, "gitlab", "glab", GLAB_SILENT);
against!(glab_silent_tunnel, "gitlab", "glab", GLAB_TUNNEL);

fn adapter(name: &str) -> Adapter {
    match load(&crate_folder().join("..").join(format!("adapters/{}.yml", name))) {
        Ok(adapter) => adapter,
        Err(refusal) => panic!("{} was refused: {} faults", name, refusal.faults.len()),
    }
}

/// Holds a failure with the exit status 1 and the standard error `stderr` to end every operation of
/// the adapter `name` with `word`.
fn assert_every_operation(name: &str, stderr: &str, word: ErrorWord) {
    let adapter = adapter(name);
    let wrong: Vec<(&str, Outcome)> = OPERATIONS
        .iter()
        .map(|(_, operation)| (*operation, word_of_failure(&adapter, operation, 1, stderr)))
        .filter(|(_, outcome)| *outcome != Outcome::Error(word))
        .collect();
    assert!(wrong.is_empty(), "{:?} is not {:?} in {:?}", stderr, word, wrong);
}

// The words of a timeout that `signed_in` lists are `unreachable` in every operation too.
// Each is given here alone, as the adapter lists it.

#[test]
fn test_gh_timeout_trying_to_log_in_is_unreachable_in_every_operation() {
    // Seen only from `gh auth status`.
    assert_every_operation("github", "Timeout trying to log in", ErrorWord::Unreachable);
}

#[test]
fn test_glab_context_deadline_exceeded_is_unreachable_in_every_operation() {
    assert_every_operation("gitlab", "context deadline exceeded", ErrorWord::Unreachable);
}

#[test]
fn test_glab_tls_handshake_timeout_is_unreachable_in_every_operation() {
    assert_every_operation("gitlab", "TLS handshake timeout", ErrorWord::Unreachable);
}

#[test]
fn test_glab_client_timeout_exceeded_is_unreachable_in_every_operation() {
    // Listed in `signed_in`, never seen.
    assert_every_operation("gitlab", "Client.Timeout exceeded", ErrorWord::Unreachable);
}

// Guards: what a broad new pattern could catch.
// Every recorded case of both adapters is held to its word by `signed_in.rs`, which runs `conform` on them.
// The names below hold words of a certificate and of a timeout.
// A name is not a failure of the network.
// The names have no space and no colon, so these guard against a pattern being made broader than the adapters list.

#[test]
fn test_gh_a_repository_not_found_stays_not_found_whatever_its_name() {
    // The recorded words, with another name.
    assert_every_operation(
        "github",
        "GraphQL: Could not resolve to a Repository with the name 'example/x509-certificate-tls-deadline-handshake'. (repository)\n",
        ErrorWord::NotFound,
    );
}

#[test]
fn test_gh_a_refused_name_stays_refused_whatever_it_holds() {
    // The recorded words, with another name.
    assert_every_operation(
        "github",
        "expected the \"[HOST/]OWNER/REPO\" format, got \"x509-certificate-tls-deadline-handshake\"\n",
        ErrorWord::Refused,
    );
}

#[test]
fn test_gh_the_other_listed_words_stay() {
    // The adapter lists these words. They are not recorded.
    for (stderr, word) in [
        ("HTTP 404", ErrorWord::NotFound),
        ("HTTP 403", ErrorWord::NoAccess),
        ("Resource not accessible", ErrorWord::NoAccess),
        ("API rate limit exceeded", ErrorWord::RateLimited),
    ] {
        assert_every_operation("github", stderr, word);
    }
    assert_eq!(
        word_of_failure(&adapter("github"), "change_checks", 1, "no checks reported"),
        Outcome::Answer("pending".to_string())
    );
}

#[test]
fn test_glab_a_signed_out_answer_stays_whatever_the_name_in_its_address() {
    // The recorded words, with another name in the address. The break of the line is left where it was.
    assert_every_operation(
        "gitlab",
        "          \n   ERROR  \n          \n  GET https://gitlab.com/api/v4/projects/example%2Fx509-certificate-tls-deadline-handshake/issues/998: 401 {message: 401        \n  Unauthorized}.                                                                                                      \n\n",
        ErrorWord::NotSignedIn,
    );
}

#[test]
fn test_glab_a_new_change_not_found_stays_whatever_the_name_in_its_recovery_file() {
    // The recorded words, with another name in the path.
    assert_every_operation(
        "gitlab",
        "Failed to create merge request. Created recovery file: /tmp/glab-config/recover/example/x509-certificate-tls-deadline-handshake/mr.json\nRun the command again with the '--recover' option to retry.\n          \n   ERROR  \n          \n  404 Not Found.                                                                                                      \n\n",
        ErrorWord::NotFound,
    );
}

#[test]
fn test_glab_a_refused_name_stays_refused_whatever_it_holds() {
    // The recorded words, with another name.
    assert_every_operation(
        "gitlab",
        "          \n   ERROR  \n          \n  expected the \"[HOST/]OWNER/[NAMESPACE/]REPO\" format, got \"x509-certificate-tls-deadline-handshake\".                  \n\n",
        ErrorWord::Refused,
    );
}

#[test]
fn test_glab_the_other_listed_words_stay() {
    // The adapter lists these words. The recordings hold only some of them.
    for (stderr, word) in [
        ("401 {message", ErrorWord::NotSignedIn),
        ("401 Unauthorized", ErrorWord::NotSignedIn),
        ("403 Forbidden", ErrorWord::NoAccess),
        ("403 {message", ErrorWord::NoAccess),
        ("404 Not Found", ErrorWord::NotFound),
        ("429 Too Many Requests", ErrorWord::RateLimited),
        ("429 {message", ErrorWord::RateLimited),
        ("Retry later", ErrorWord::RateLimited),
    ] {
        assert_every_operation("gitlab", stderr, word);
    }
}
