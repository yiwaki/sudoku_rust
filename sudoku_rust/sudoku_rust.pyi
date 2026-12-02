from jaxtyping import UInt16
from numpy.typing import NDArray

__version__: str

def solve(x: UInt16[NDArray, "9 9"]) -> UInt16[NDArray, "9 9"]: ...  # noqa: F722
def check(x: UInt16[NDArray, "9 9"]) -> bool: ...  # noqa: F722
