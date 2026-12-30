"""Finish exposed deck lips and rails after Site geometry is complete."""


def finish_edges(site, footprint):
    """Visit each occupied edge after cutaways and placements are final."""
    for z in (0, 1, 2):
        for x, y in footprint:
            if not site.block(x, y, z):
                continue
            for u, v, sign in [(x + 1, y, "-"), (x, y + 1, "")]:
                _finish_edge(site, (x, y, z), (u, v, z), sign)


def _finish_edge(site, cell, neighbour, sign):
    """Choose the edge finish for an occupied cell and its neighbour."""
    if cell[2] == 0:
        _finish_ground_edge(site, cell, neighbour, sign)
    else:
        _finish_upper_edge(site, cell, neighbour, sign)


def _finish_ground_edge(site, cell, neighbour, sign):
    """Leave the curved road well open at street level."""
    u, v, z = neighbour
    if not site.block(*neighbour) and (u, v) not in site.curves:
        lip = "lattice" if cell[:2] in site.trusses else site.lip
        site.mark(sign + "e." + lip, (u, v, z))


def _finish_upper_edge(site, cell, neighbour, sign):
    """Close a gallery face only when its support is visible."""
    _, _, z = cell
    u, v, _ = neighbour
    prefix = "+" if cell in site.ledges else ""
    if site.block(*neighbour):
        if prefix and neighbour not in site.ledges:
            site.mark(":" + sign + "e." + site.lip, (u, v, z))
        return
    # Flights run along y. Only that edge admits the climber.
    if cell in site.exits and cell[0] == u:
        return
    site.mark(prefix + sign + "e." + site.lip, (u, v, z))
    if cell not in site.openings:
        site.mark(prefix + sign + "r." + site.rail, (u, v, z))
