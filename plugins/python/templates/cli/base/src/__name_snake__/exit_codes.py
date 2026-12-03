"""Process exit codes. Scripts and CI rely on these values; do not renumber them."""

from enum import IntEnum


class ExitCode(IntEnum):
    OK = 0
    FAILURE = 1  # the command ran and failed (missing file, bad data)
    USAGE = 2  # invalid command line (same code argparse uses)
