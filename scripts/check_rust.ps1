$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$manifest = "c:\Users\admin\Desktop\rust\solutions\stage-1\Cargo.toml"

Write-Host "=== 1. cargo fmt --check ==="
cargo fmt --manifest-path $manifest -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "=== 2. cargo clippy ==="
cargo clippy --manifest-path $manifest --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "=== 3. cargo test ==="
cargo test --manifest-path $manifest
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "ALL CHECKS PASSED"
