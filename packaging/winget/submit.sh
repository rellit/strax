#!/usr/bin/env bash
# Submits a released version of Strax to winget as a pull request at
# microsoft/winget-pkgs: fills the manifests in packaging/winget with the
# version, the release day, the checksum of the MSI and its file types,
# writes them as one commit to a branch of the fork under the token's
# account and opens the pull request, for a new package as for a new
# version. An open pull request for the same version is updated instead;
# open pull requests for older versions are closed afterwards with a link
# to the new one (otherwise one more piles up with each release while
# winget has taken none). If one for a newer version is open, it submits
# nothing. The same as packaging/winget/submit.sh in Franko.
#
# .github/workflows/publish.yml runs it after each release; the setup is in
# docs/RELEASE.md, section "winget".
#
# usage: packaging/winget/submit.sh IDENTIFIER VERSION [--dry-run]
#
#   IDENTIFIER  the winget package, e.g. rellit.Strax (repository variable
#               WINGET_IDENTIFIER); its templates are packaging/winget/
#               IDENTIFIER*.yaml
#   VERSION     the released version without "v", e.g. 0.4.0
#   --dry-run   fill and check the manifests, show what would happen and
#               change nothing
#
#   GH_TOKEN    classic personal access token with the scopes public_repo
#               and workflow (secret WINGET_TOKEN); the pull request comes
#               from its account. Locally, a signed-in gh does as well.
#
# Needs gh, curl and python3, as on the GitHub runners.

set -euo pipefail

id=${1:?usage: submit.sh IDENTIFIER VERSION [--dry-run]}
version=${2:?usage: submit.sh IDENTIFIER VERSION [--dry-run]}
dry_run=false
[ "${3:-}" = --dry-run ] && dry_run=true

here=$(cd "$(dirname "$0")" && pwd)
repository=rellit/strax
upstream=microsoft/winget-pkgs
msi="strax-$version-windows-x86_64.msi"

# winget takes no pre-releases.
if ! [[ "$version" =~ ^[0-9]+(\.[0-9]+)*$ ]]; then
    echo "not a release version: $version" >&2
    exit 2
fi
shopt -s nullglob
templates=("$here/$id".*yaml)
if [ ${#templates[@]} -lt 3 ]; then
    echo "no manifests for $id in $here" >&2
    exit 2
fi
# The folder in winget-pkgs: manifests/r/rellit/Strax/0.4.0.
first=${id:0:1}
package_dir="manifests/${first,,}/${id//.//}"
target="$package_dir/$version"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Writes the filled manifests to $work/$target.
fill_manifests() {
    local sha256 date extensions template
    curl -fsSL -o "$work/SHA256SUMS" \
        "https://github.com/$repository/releases/download/v$version/SHA256SUMS"
    sha256=$(awk -v f="$msi" '$2 == f || $2 == "*" f { print toupper($1) }' "$work/SHA256SUMS")
    if ! [[ $sha256 =~ ^[0-9A-F]{64}$ ]]; then
        echo "no checksum for $msi in SHA256SUMS" >&2
        exit 1
    fi
    date=$(gh api "repos/$repository/releases/tags/v$version" --jq '.published_at // "" | .[:10]')
    if ! [[ $date =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
        echo "v$version is not a published release" >&2
        exit 1
    fi
    # The file types the MSI offers Strax for, kept in one place.
    extensions=$(sed -n 's/^ *<?define FileTypes = \(.*\) ?>$/\1/p' "$here/../windows/strax.wxs" |
        tr ';' '\n' | sed 's/^\.//' | LC_ALL=C sort | paste -sd, -)
    if [ -z "$extensions" ]; then
        echo "no FileTypes in packaging/windows/strax.wxs" >&2
        exit 1
    fi

    mkdir -p "$work/$target"
    for template in "${templates[@]}"; do
        # The comments are for this repository; winget gets the schema line.
        sed -e '/^# yaml-language-server:/!{/^#/d}' \
            -e "s/@VERSION@/$version/g" \
            -e "s/@DATE@/$date/g" \
            -e "s/@SHA256_WINDOWS_X86_64_MSI@/$sha256/g" \
            "$template" |
            awk -v list="$extensions" '
                /^ *- "@FILE_EXTENSION@"$/ {
                    indent = substr($0, 1, index($0, "-") - 1)
                    n = split(list, extension, ",")
                    for (i = 1; i <= n; i++) print indent "- " extension[i]
                    next
                }
                { print }' > "$work/$target/${template##*/}"
    done

    local manifests=("$work/$target"/*.yaml)
    if grep -n '@[A-Z0-9_]*@' "${manifests[@]}"; then
        echo "placeholders left (see above)" >&2
        exit 1
    fi
    for manifest in "${manifests[@]}"; do
        if ! grep -q "^PackageIdentifier: $id$" "$manifest" ||
            ! grep -q "^PackageVersion: \"$version\"$" "$manifest"; then
            echo "${manifest##*/} is not $id $version" >&2
            exit 1
        fi
    done
}

exists() { gh api "$1" --silent > /dev/null 2>&1; }

# Whether version $1 is newer than version $2.
newer() {
    [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -V | tail -n1)" = "$1" ]
}

fill_manifests
if exists "repos/$upstream/contents/$target"; then
    echo "winget already has $id $version."
    exit 0
fi
owner=$(gh api user --jq .login)
fork="$owner/winget-pkgs"
branch="$id-$version"

# Own open pull requests for the package, one per line: number, version and
# branch. The version comes from the branch: rellit.Strax-0.4.0 from this
# script, rellit.Strax-0.2.0-<GUID> from Komac.
gh pr list --repo "$upstream" --state open --author "$owner" --search "$id in:title" \
    --limit 100 --json number,headRefName > "$work/prs.json"
python3 - "$id" "$work/prs.json" > "$work/prs.txt" <<'EOF'
import json, re, sys
package, path = sys.argv[1:]
with open(path, encoding="utf-8") as file:
    for pr in json.load(file):
        branch = pr["headRefName"]
        match = re.fullmatch(re.escape(package) + r"-(\d+(?:\.\d+)*)(?:-[0-9A-Fa-f]{32})?", branch)
        if match:
            print(pr["number"], match.group(1), branch)
EOF
current=''
older=()
while read -r number pr_version pr_branch; do
    if [ "$pr_version" = "$version" ]; then
        current=$number
        branch=$pr_branch
    elif newer "$pr_version" "$version"; then
        echo "There is an open pull request for the newer version $pr_version: #$number"
        exit 0
    else
        older+=("$number $pr_version $pr_branch")
    fi
done < "$work/prs.txt"

# Titles as usual in winget-pkgs.
if exists "repos/$upstream/contents/$package_dir"; then
    title="New version: $id version $version"
else
    title="New package: $id version $version"
fi

release="https://github.com/$repository/releases/tag/v$version"
cat > "$work/body.md" <<EOF
## 📖 Description

$title – [Strax](https://strax-edit.dev/), a lean text editor that starts in under 150 ms
(MIT). Installer: the MSI (x64) of the [GitHub release $version]($release); per-machine,
silent with \`msiexec /qn\`, upgrades over the fixed UpgradeCode.

Submitted by the publish workflow of [$repository](https://github.com/$repository)
(\`packaging/winget/submit.sh\`); the manifests follow the 1.28 schemas.

## ✅ Checklist

- [x] Signed the [Contributor License Agreement](https://cla.opensource.microsoft.com)
- [ ] Linked to an issue (if applicable)

## 📦 Manifest Checklist

- [x] Checked that there aren't other open [pull requests](https://github.com/microsoft/winget-pkgs/pulls) for the same manifest update/change
- [x] This PR only modifies one (1) manifest
- [ ] Validated manifest locally with \`winget validate --manifest <path>\` ([validation guide](https://github.com/microsoft/winget-pkgs/blob/master/doc/ValidationFailureGuide.md))
- [ ] Tested manifest locally with \`winget install --manifest <path>\`
- [x] Manifest conforms to the [1.28 schema](https://github.com/microsoft/winget-pkgs/tree/master/doc/manifest/schema/1.28.0)
EOF

if $dry_run; then
    if [ -n "$current" ]; then
        echo "Dry run: would update pull request #$current: $title"
    else
        echo "Dry run: would submit from $fork, branch $branch: $title"
    fi
    for entry in "${older[@]}"; do
        read -r number pr_version pr_branch <<< "$entry"
        echo "Dry run: would close #$number (version $pr_version) and delete $pr_branch"
    done
    for manifest in "$work/$target"/*.yaml; do
        echo "--- $target/${manifest##*/}"
        cat "$manifest"
    done
    echo "--- pull request"
    cat "$work/body.md"
    exit 0
fi

if ! exists "repos/$fork"; then
    echo "Creating the fork $fork …"
    gh api --method POST "repos/$upstream/forks" -F default_branch_only=true --silent
    for _ in $(seq 1 30); do
        exists "repos/$fork" && break
        sleep 10
    done
fi

# One commit on the latest winget-pkgs: a fork shares its objects with the
# original, so the fork itself need not be up to date.
base=$(gh api "repos/$upstream/git/ref/heads/master" --jq .object.sha)
base_tree=$(gh api "repos/$upstream/git/commits/$base" --jq .tree.sha)
python3 - "$base_tree" "$target" "$work/$target"/*.yaml > "$work/tree.json" <<'EOF'
import json, pathlib, sys
base_tree, target, *files = sys.argv[1:]
tree = [
    {"path": f"{target}/{pathlib.Path(f).name}", "mode": "100644", "type": "blob",
     "content": pathlib.Path(f).read_text(encoding="utf-8")}
    for f in files
]
print(json.dumps({"base_tree": base_tree, "tree": tree}))
EOF
tree=$(gh api --method POST "repos/$fork/git/trees" --input "$work/tree.json" --jq .sha)
commit=$(gh api --method POST "repos/$fork/git/commits" -f message="$title" -f tree="$tree" \
    -f "parents[]=$base" --jq .sha)
if exists "repos/$fork/git/ref/heads/$branch"; then
    gh api --method PATCH "repos/$fork/git/refs/heads/$branch" -f sha="$commit" -F force=true --silent
else
    gh api --method POST "repos/$fork/git/refs" -f ref="refs/heads/$branch" -f sha="$commit" --silent
fi

if [ -n "$current" ]; then
    # The new commit is in the pull request already; the title follows in
    # case winget has taken the package meanwhile.
    gh pr edit "$current" --repo "$upstream" --title "$title" > /dev/null
    number=$current
    echo "Updated pull request #$number: https://github.com/$upstream/pull/$number"
else
    url=$(gh pr create --repo "$upstream" --base master --head "$owner:$branch" \
        --title "$title" --body-file "$work/body.md")
    echo "$url"
    number=${url##*/}
fi

for entry in "${older[@]}"; do
    read -r old_number pr_version pr_branch <<< "$entry"
    echo "Closing #$old_number (version $pr_version) …"
    gh pr close "$old_number" --repo "$upstream" --comment "Superseded by #$number (version $version)."
    gh api --method DELETE "repos/$fork/git/refs/heads/$pr_branch" --silent ||
        echo "could not delete the branch $pr_branch of $fork" >&2
done
