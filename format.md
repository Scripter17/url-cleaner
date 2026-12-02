# Formatting

For simplicity, CLI, Site, and Site CLIent use a single format for task and result streams.

Where applicable, other frontends should try to mimic this format.

## Behavior

- The amount and order of output lines corresponds exactly to the amount and order of input lines.

- Frontends and clients to frontends will never require that the stream of inputs be continued or terminated before returning outputs for all terminated input lines.

  - "Terminated input lines" refers to input lines succeeded by a line separator, chunk ending, or stream termination.

    - If the input is a stream of lines that doesn't end in a line separator and isn't closed before all output lines are recieved, a deadlock will occur because the frontend hasn't been told the line has been terminated.

      - This can be resolved by either closing the input stream when it's done or appending a line separator.

## Lines

Both `\r\n` and `\n` are valid line separators and can be mixed arbitrarily.

Whether or not the empty string contains zero lines or one empty line is avoided by ignoring empty lines.

Whether or not a trailing line separator counts as zero trailing lines or one trailing empty line is avoided by ignoring empty lines.

## Chunks

A stream of chunks is a stream of each chunk's lines.

Whether or not the empty chunk contains zero lines or one empty line is avoided by ignoring empty lines.

Whether or not a trailing line separator counts as zero trailing lines or one trailing empty line is avoided by ignoring empty lines.

## Input

For each line:

- If it is empty, it is ignored.

- If it starts with an ASCII letter, `{`, or `"`, it is a task line:

  - If it starts with an ASCII letter it is parsed as a URL.

  - If it starts with `{` it parsed as a JSON encoded task.

  - If it starts with `"` it parsed as a JSON encoded task.

- Otherwise, the corresponding output line has a similarly unspecified but non-empty content, however the frontend will still return exactly one output line for it.

## Output

There are two flags, "brief unchanged" and "brief error", that affect the formatting of the output.

Frontends should by default disable both of them and, if possible, allow clients to enable any or all of them in the Job config.

For each line:

- If it is empty, it is ignored.

- If it starts with a lowercase ASCII letter, a `=`, or a `-`, it is a result line.

  - If it starts with a lowercase ASCII letter, it is its corresponding task's output.

  - If it starts with `=`, it is a success result whose input was already clean.

    - If "brief unchanged" is disabled, it will never start with `=`.

    - Please note that this is done by checking if any Action ever returns `true`, allowing for false negatives.

  - If it starts with `-`, it is an error result.

    - If "brief error" is enabled, the rest of the line is empty.

    - If "brief error" is disabled, the rest of the line is a non-empty string detailing the error.

- Otherwise, the corresponding input line had a similarly unspecified but non-empty content and the client may be assumed to understand how to process it.

Frontends should, but are not required to:

- Explicitly state if and when any of the following or other additional guarantees are followed.

- Prefer returning lines separated by `\n` rather than `\r\n`.

- For lines output, output a line separator after every line, including the last one.

- For chunks output, output a line separator after every line, excluding the last one.

- Never output an empty chunk.
