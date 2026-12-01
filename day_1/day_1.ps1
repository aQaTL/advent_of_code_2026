Set-StrictMode -Version 3.0

$input_file = "inputs/day_1.txt"
[Int64[]]$data = Get-Content $input_file

$sorted_by_occurrence = $data `
    | ForEach-Object `
        { $occurrences = @{ } } `
        { $occurrences[$_] += 1 } `
        { $occurrences.GetEnumerator() } `
    | Sort-Object -Property Value -Descending `
    | Select-Object -ExpandProperty Key `

$sorted_by_occurrence `
    | Select-Object -First 3 `
    | ForEach-Object `
        -Begin { [Int64]$part_1 = 1 } `
        -Process { $part_1 *= $_ } `

Write-Output "Part 1: ${part_1}"

$sorted_by_occurrence `
    | Select-Object -Last 3 `
    | ForEach-Object `
        -Begin { [Int64]$part_2 = 1 } `
        -Process { $part_2 *= $_ } `

Write-Output "Part 2: ${part_2}"
