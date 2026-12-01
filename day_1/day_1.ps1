Set-StrictMode -Version 3.0

$input_file = "inputs/day_1.txt"
[Int64[]]$data = Get-Content $input_file

$occurrences = @{}
foreach ($v in $data)
{
    $occurrences[$v] += 1
}

$occurrences.GetEnumerator() `
    | Sort-Object -Property Value -Descending `
    | Select-Object -First 3 `
    | ForEach-Object `
        -Begin { [Int64]$result = 1 } `
        -Process { $result *= $_.Key } `

Write-Output "Part 1: ${result}"

$occurrences.GetEnumerator() `
    | Sort-Object -Property Value `
    | Select-Object -First 3 `
    | ForEach-Object `
        -Begin { [Int64]$result = 1 } `
        -Process { $result *= $_.Key } `

Write-Output "Part 2: ${result}"
