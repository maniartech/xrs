# The 2024 xrs code (reference only)

This is xrs as it was before the port (last pushed 2024-10): parts of calc and
statistics, with its own API (values by `Vec`, `panic!` on bad input, plain `f64`
results). It isn't built or tested. The port takes algorithms from here where they
give the same answers as Go (roman, arabic, base, matrix), then this folder goes.
