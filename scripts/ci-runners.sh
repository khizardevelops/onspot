#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Switches the read-only Linux CI to Blacksmith runners, or back to GitHub's.
# The workflows read these repository variables, so no workflow file changes
# when moving between providers. See docs/architecture/CI-RUNNERS.md.
#
# Usage:
#   scripts/ci-runners.sh status
#   scripts/ci-runners.sh enable            # read-only Linux CI
#   scripts/ci-runners.sh enable --packages # also the Rune Linux/Windows installers
#   scripts/ci-runners.sh disable

set -euo pipefail

readonly LINUX_RUNNER="blacksmith-4vcpu-ubuntu-2404"
readonly LINUX_PACKAGE_RUNNER="blacksmith-4vcpu-ubuntu-2204"
readonly LINUX_ARM_PACKAGE_RUNNER="blacksmith-4vcpu-ubuntu-2204-arm"
readonly WINDOWS_RUNNER="blacksmith-4vcpu-windows-2025"

readonly ALL_VARIABLES=(
	CI_LINUX_RUNNER
	CI_LINUX_PACKAGE_RUNNER
	CI_LINUX_ARM_PACKAGE_RUNNER
	CI_WINDOWS_RUNNER
	CI_MACOS_RUNNER
	CI_MACOS_INTEL_RUNNER
)

usage() {
	echo "usage: $0 status|enable [--packages]|disable" >&2
	exit 2
}

set_variable() {
	gh variable set "$1" --body "$2" >/dev/null
	echo "set $1=$2"
}

delete_variable() {
	if gh variable delete "$1" >/dev/null 2>&1; then
		echo "unset $1"
	fi
}

status() {
	echo "repository variables:"
	gh variable list
	echo
	echo "self-hosted runners GitHub currently reports:"
	gh api repos/{owner}/{repo}/actions/runners \
		--jq '.runners[]? | "  \(.name) \(.status) \(.labels | map(.name) | join(","))"' || true
	echo
	echo "Blacksmith provisions runners on demand; an empty list is normal."
	echo "If jobs queue on a blacksmith-* label, install the Blacksmith GitHub App."
}

case "${1:-}" in
	status)
		status
		;;
	enable)
		set_variable CI_LINUX_RUNNER "$LINUX_RUNNER"
		if [[ "${2:-}" == "--packages" ]]; then
			set_variable CI_LINUX_PACKAGE_RUNNER "$LINUX_PACKAGE_RUNNER"
			set_variable CI_LINUX_ARM_PACKAGE_RUNNER "$LINUX_ARM_PACKAGE_RUNNER"
			set_variable CI_WINDOWS_RUNNER "$WINDOWS_RUNNER"
		fi
		echo
		echo "macOS, release, signing and deploy jobs stay on GitHub-hosted runners."
		;;
	disable)
		for variable in "${ALL_VARIABLES[@]}"; do
			delete_variable "$variable"
		done
		;;
	*)
		usage
		;;
esac
