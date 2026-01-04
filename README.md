# Skeletonize

Sometimes a weaving pattern calls for more treadles than you have available to
you. In these cases, it can be possible to change the treadling from
one-treadle-per-pick to two-treadles-per-pick, and by doing so, reduce the
number of treadles necessary. This new treadling is known as a skeleton
tie-up.

This is a Rust library for producing skeleton treadlings, based on Tim
McLarnan's ["Tim's Rudimentary Treadle
Reducer"](https://www.cs.earlham.edu/~timm/treadle/technical.html). It's limited
to a maximum of 64 shafts, but if your loom has over 64 shafts, you're probably
not constrained by treadle count.