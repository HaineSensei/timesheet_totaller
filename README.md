# Timesheet Totaller

A simple tool for totalling hours from CSV timesheets.

## Usage

```bash
cargo run <timesheet.csv>
```

## CSV Format

Expected format:
```csv
date, start, end
<date>, <time>, <time>
<date>, <time>, <time>
...
```

**Time format:** `hours:minutes` in 24-hour format (supports extended hours like `26:30` for next day)

**Date format:** Any format not containing commas

### Special Cases

- **Midnight handling:** `00:00` as start = beginning of day, as end = end of day
  ```
  Today,00:00,00:00 // treated as full 24 hours
  ```
- **Extended hours:** `26:30` means `02:30` the next day (forward only)
- **Whitespace:** Handled around times

## Claude Involvement

Claude helped clean up this README but had no involvement with the actual code.
