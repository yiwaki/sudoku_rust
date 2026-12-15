import numpy as np
from numpy.typing import NDArray

__version__: str

def solve(problem: NDArray[np.uint16]) -> NDArray[np.uint16]: ...
def check(solution: NDArray[np.uint16]) -> bool: ...
