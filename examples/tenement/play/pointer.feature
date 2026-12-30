Feature: Inspect the square that will receive the order

  Scenario: Move the pointer across the street
    Given a live street with two distant walkable squares
    When the pointer sweeps between them before the next tick
    Then the marker and price refer to the last square without spending AP

  Scenario: Leave the map during a sweep
    Given a live street with two distant walkable squares
    When the pointer leaves the map after a sweep
    Then the target marker and actionable preview are absent
