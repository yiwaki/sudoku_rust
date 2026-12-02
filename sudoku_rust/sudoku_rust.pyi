from numpy.typing import NDArray
from jaxtyping import UInt16

__version__: str

def solve(x: UInt16[NDArray, "9 9"]) -> UInt16[NDArray, "9 9"]: ...
def check(x: UInt16[NDArray, "9 9"]) -> bool: ...
