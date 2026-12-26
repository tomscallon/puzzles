# Nurikabe

[Nurikabe](https://en.wikipedia.org/wiki/Nurikabe_(puzzle)) is a puzzle allegedly created by the Japanese publisher Nikoli. It involves associating to each cell in a grid a dot or shade, following various rules. While working through the 5×5 puzzles from the [Big Book of Nurikabe](https://www.amazon.com/big-book-Nurikabe-Over-Puzzles/dp/1506005535/ref=sr_1_1?crid=XAXHHSYT7VSD&dib=eyJ2IjoiMSJ9.brEN7Pdjc9w0AEqgyPE0Svth9WqnwVyANMNHDrp756Q2WcdepT7Lmf7lX0e6PojUAAkSWn_9CZBb7i_ScW3IAROd1OQ-lH0Q1IkBsvJRaS-uGL2faBf0AGXFBC1G86M4AAUVIoBnXrj2XeH_8CgfLWD9QaiNRyGfwfE2Kx28wSICfPmpr9P564BhOj81vUqFusv3eCxdoKljZZ2BZv7hsU90gmExWF8lNZaUKSCqZOM.NY-_JROwBz855NRhXVpAD3-irX64bse81xboYcaMymY&dib_tag=se&keywords=nurikabe+puzzle+book&qid=1798323132&sprefix=nurikabe%2Caps%2C159&sr=8-1), I notice something curious: many puzzles felt "similar" to each other. The same combinations of clues seemed to appear frequently, just in different orientations. This got me thinking: if we account for rotation, reflection, and any other notion of "similarity," how many _truly_ unique Nurikabe puzzles are there?

This repository exists to answer that question!

## The Puzzle

Consider the example puzzle below, taken from the Wikipedia page for Nurikabe:

![An example 10×9 Nurikabe puzzle](docs/images/example-10x9.png)

Here we see a puzzle consists of:

- A grid of **cells** with `c` columns and `r` (10 and 9, respectively, in this example)
  - Two cells are considered **connected** if:
    - They are the same color, and
    - Either:
      - They share a horizontal or vertical border (diagonals don't count)
      - You can follow a series of connected cells to get from one to the other
- A handful of **numbered** cells, each of which identifies a unique **island**'s size
  - The **size** of an island is the number of connected island cells it contains

The puzzle has a unique solution, following these rules:

- Each cell must be marked **island** ( · ) or **sea** (■)
  - On paper, islands are typically marked with a dot ( · )
  - On paper, seas are typically marked by shading in the cell (■)
- Each numbered cell `x` is contained in an island whose size is `x`
- Each island contains exactly one numbered cell (i.e. no two distinct islands are connected)
- All sea cells are connected

![The solution to the example puzzle above](docs/images/example-10x9-solved.png)
