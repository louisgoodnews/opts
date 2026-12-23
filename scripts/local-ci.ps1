# Starts the local CI (scripts/local_ci.py) on Windows; see --help and scripts/ci/README.md.
$script = Join-Path $PSScriptRoot "local_ci.py"
# `python3` on Windows may be a shortcut to the Microsoft Store: every candidate is tried first.
foreach ($python in @(@("py", "-3"), @("python"), @("python3"))) {
    if (-not (Get-Command $python[0] -ErrorAction SilentlyContinue)) { continue }
    $first = @($python | Select-Object -Skip 1)
    & $python[0] @first -c "import sys; sys.exit(sys.version_info < (3, 11))" 2>$null
    if ($LASTEXITCODE -eq 0) {
        & $python[0] @first $script @args
        exit $LASTEXITCODE
    }
}
[Console]::Error.WriteLine("local-ci: Python 3.11 or newer is needed: https://www.python.org")
exit 2
