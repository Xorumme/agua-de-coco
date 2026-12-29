#!/usr/bin/env bash
# Builds trail.{1m,2m,pc}.dxil from steady.hlsl: the title's own resolve (STEADY_FRAMES=0) with the trail rule.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here"
dxc="${DXC:-dxc}"
rule=(-DSTEADY_FRAMES=0 -DTRAIL_FRAMES=2 -DTRAIL_FROM=0.5f -DTRAIL_TO=2.0f)
make() { out="$1"; shift; "$dxc" -nologo -T cs_6_6 -E main -HV 2021 -O3 -Qstrip_reflect -Qstrip_debug -WX "${rule[@]}" "$@" -I . -Fo "$out" steady.hlsl; }
make trail.pc.dxil -DSTEADY_PC_ROOT
make trail.1m.dxil -DLARP_VIEW_HEAP_SIZE=1000000u
make trail.2m.dxil -DLARP_VIEW_HEAP_SIZE=2097152u
sha256sum steady.1m.dxil steady.2m.dxil steady.pc.dxil trail.1m.dxil trail.2m.dxil trail.pc.dxil \
    steady.hlsl steady_heap_layout.hlsli steady_heap_root.hlsli steady_pc_root.hlsli | sed 's/ \*/  /' > SHA256SUMS
