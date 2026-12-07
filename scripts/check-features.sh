#!/usr/bin/env bash
# SPDX-FileCopyrightText: 2024 - 2026 staticdatagen contributors
# SPDX-License-Identifier: Apache-2.0 OR MIT
#
# Feature powerset gate (REPO-STANDARD section 6): checks the crate with
# no default features, each declared feature singly, pairwise combinations
# of active optional features, and all features enabled.
set -euo pipefail
cd "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "== --no-default-features"
cargo check --all-targets --locked --no-default-features

for feat in minimal async serde rss sitemap i18n server full; do
  echo "== --no-default-features --features ${feat}"
  cargo check --all-targets --locked --no-default-features --features "${feat}"
done

for pair in "rss,sitemap" "rss,i18n" "rss,server" "sitemap,i18n" "sitemap,server" "i18n,server"; do
  echo "== --no-default-features --features ${pair}"
  cargo check --all-targets --locked --no-default-features --features "${pair}"
done

echo "== --all-features"
cargo check --all-targets --locked --all-features
echo "ok: all feature combinations compile cleanly"
