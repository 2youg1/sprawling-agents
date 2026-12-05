// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Copyright (c) 2026 2youg1 and the sprawling contributors

use super::findings;

const ATTESTED: &str = "jobs:
  archive:
    runs-on: ubuntu-latest
  publish:
    permissions:
      contents: write
      id-token: write
      attestations: write
    steps:
      # the glob `gh release create` attaches below
      - uses: actions/attest-build-provenance@v4
        with:
          subject-path: assets/*.zip
      - name: attach the archives to the tag
        run: |
          gh release create \"${GITHUB_REF_NAME}\" assets/*.zip \
            --prerelease
  channel:
    permissions:
      id-token: write
";

#[test]
fn the_attaching_job_is_the_one_that_runs_the_command_through_its_continuations() {
    let commented = ATTESTED.replace(
        "  archive:\n",
        "  archive:\n    # `gh release create` runs in publish, below\n",
    );
    let continued = ATTESTED.replace(
        "assets/*.zip --prerelease",
        "\\\n            assets/*.zip \\\n            --prerelease",
    );
    assert_ne!(continued, ATTESTED);
    assert_eq!(findings(&commented), Vec::<String>::new());
    assert_eq!(findings(&continued), Vec::<String>::new());
}
