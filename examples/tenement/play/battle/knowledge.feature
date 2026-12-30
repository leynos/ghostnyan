Feature: Knowledge changes during a mission
  Scenario: Lose sight of a scout
    Given a guard can shoot the scout in a corridor
    When the scout turns behind cover
    Then the guard investigates her last visible position

  Scenario: Isolate a working radio
    Given the guard has sent a report to the shield
    When the radio loses power
    Then the report survives but cannot be renewed

  Scenario: Prune a dominated approach
    Given a small exhaustive search with two approaches
    When the planner prunes the weaker continuation
    Then the value and stable winner match the exhaustive search
