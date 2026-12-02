import numpy as np
from numpy.typing import NDArray

__version__: str

def solve(x: NDArray[np.uint16]) -> NDArray[np.uint16]: ...
def check(x: NDArray[np.uint16]) -> bool: ...
