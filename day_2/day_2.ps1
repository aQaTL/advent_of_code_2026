param (
    [string]$data
)

Set-StrictMode -Version 3.0

enum Waypoint {
    r = 0;
    o = 1;
    y = 2;
    g = 3;
    b = 4;
    v = 5;
}

$input_file = "inputs/day_2.txt"
if ([string]::IsNullOrWhiteSpace($data)) {
    [string]$data = (Get-Content $input_file -Raw).Trim()
}

function solve_p1 {
    param(
        [string]$data
    )
    [Waypoint[]]$waypoints = $data.ToCharArray() | ForEach-Object { [string]$_ }

    return $waypoints `
        | ForEach-Object `
            -Begin { $prev_idx = 0 } `
            -Process {
                [int]$idx = $_
                $travel = $idx -ne $prev_idx ? $idx - $prev_idx % 6 : 6
                if ($travel -lt 0) {
                    $travel += 6
                }

                $prev_idx = $idx
                return $travel
            } `
        | Measure-Object -Sum `
        | Select-Object -ExpandProperty Sum
}

$part_1 = solve_p1 $data
echo "Part 1: ${part_1}"
