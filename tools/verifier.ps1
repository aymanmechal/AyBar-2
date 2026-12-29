# Tout verifier sans ouvrir de fenetre : clippy, tests, captures. S'arrete a la premiere erreur.
Set-Location (Split-Path $PSScriptRoot)
cargo clippy --release --locked '--' -D warnings
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo test --locked
if ($LASTEXITCODE) { exit $LASTEXITCODE }
cargo run --release --locked '--' --captures captures
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Write-Host 'Tout est bon. Regarde les images du dossier captures.'
