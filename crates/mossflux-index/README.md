# mossflux-index

In-memory fingerprint index for [mossflux](https://mossflux.com): a
popcount-sorted arena, exact threshold and kNN search under four coefficients,
an inverted bitmap, incremental append, and a reader for chemfp FPS files.

Every answer equals a brute-force scan. No `unsafe` code.

Documentation: [mossflux.com/docs](https://mossflux.com/docs/).
Licence: MIT or Apache-2.0.
