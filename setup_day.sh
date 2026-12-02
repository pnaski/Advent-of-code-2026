#!/usr/bin/env bash
set -euo pipefail

day="${1:-}"
if [[ ! "$day" =~ ^[0-9]{1,2}$ ]]; then
    printf 'Usage: %s <day 1-12>\n' "$0" >&2
    exit 1
fi

day=$((10#$day))
if (( day < 1 || day > 12 )); then
    printf 'Day must be between 1 and 12.\n' >&2
    exit 1
fi

day_zeros=$(printf '%02d' "$day")
module="day_${day_zeros}"
source_path="src/days/${module}.rs"
module_decl="pub mod ${module};"
solver_arm="        ${day} => advent_of_code_2026::days::${module}::solve,"

for required_file in day_template.rs src/days/mod.rs src/main.rs; do
    if [[ ! -f "$required_file" ]]; then
        printf 'Required file not found: %s\n' "$required_file" >&2
        exit 1
    fi
done

if ! sed -n '/^fn select_day(/,/^[[:space:]]*_ => {/p' src/main.rs | grep -Fq '_ => {'; then
    printf 'Could not find the fallback arm inside select_day in src/main.rs.\n' >&2
    exit 1
fi

if [[ -e "$source_path" ]] \
    || grep -Fqx "$module_decl" src/days/mod.rs \
    || grep -Fqx "$solver_arm" src/main.rs; then
    printf 'Day %s is already registered.\n' "$day" >&2
    exit 1
fi

mkdir -p "inputs/day_${day}"
touch "inputs/day_${day}/test.txt"
cp day_template.rs "$source_path"
printf '%s\n' "$module_decl" >> src/days/mod.rs
sed -i "/^fn select_day(/,/^[[:space:]]*_ => {/ {
    /^[[:space:]]*_ => {/i\\$solver_arm
}" src/main.rs
