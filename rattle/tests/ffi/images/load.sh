#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: LicenseRef-MITNC-1.0

# Takes the loader and a shared object.
exec "$1" "$(realpath "$2")"
