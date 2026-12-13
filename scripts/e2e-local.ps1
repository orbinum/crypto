# Wallet → runtime, across the local repos (siblings of this one):
#   1. orbinum/crypto   builds @orbinum/crypto (wasm)                     [WSL]
#   2. wallet-sdk   proves unshield + transfer with it, writes them    [Windows, pnpm]
#   3. node         orbinum-stark-verifier verifies those proofs          [WSL]
# Rust runs in WSL; Node and pnpm on Windows. wallet-sdk links the package with
# "@orbinum/crypto": "link:../crypto/crates/wasm/pkg"; node depends on
# ../crypto/crates/* by path.
param([string]$Distro = "Debian")
$ErrorActionPreference = "Stop"

$zk = (Resolve-Path "$PSScriptRoot\..").Path
$dev = Split-Path $zk
$proofs = Join-Path $zk "target\e2e\proofs.json"
function To-Wsl([string]$p) { "/mnt/" + $p.Substring(0, 1).ToLower() + $p.Substring(2).Replace('\', '/') }
function In-Wsl([string]$cmd) {
    $env:MSYS_NO_PATHCONV = "1"
    wsl -d $Distro -- bash -lc $cmd
    if ($LASTEXITCODE -ne 0) { throw "failed in WSL: $cmd" }
}

Write-Host "== 1/3 orbinum/crypto: build @orbinum/crypto"
In-Wsl "cd '$(To-Wsl $zk)' && CARGO_TARGET_DIR=`$HOME/.cache/orbinum-crypto scripts/build-wasm.sh"

Write-Host "== 2/3 wallet-sdk: prove with the wasm prover"
Push-Location (Join-Path $dev "wallet-sdk")
try {
    $env:ORBINUM_E2E_OUT = $proofs
    pnpm exec vitest run tests/protocol/pq
    if ($LASTEXITCODE -ne 0) { throw "wallet-sdk pq tests failed" }
} finally { Pop-Location; Remove-Item Env:ORBINUM_E2E_OUT }

Write-Host "== 3/3 node: verify the wallet's proofs in orbinum-stark-verifier"
In-Wsl "cd '$(To-Wsl (Join-Path $dev 'node'))' && CARGO_TARGET_DIR=`$HOME/.cache/orbinum-node ORBINUM_E2E_PROOFS='$(To-Wsl $proofs)' cargo test -q -p orbinum-stark-verifier --test stark -- --include-ignored"

Write-Host "== e2e ok: wallet-sdk proofs verify in the node"
