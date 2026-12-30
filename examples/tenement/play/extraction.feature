Feature: A squad shares one operation
  Scenario: Extract a package
    Given a squad in the housing estate
    When the scout takes the package and returns
    Then the operation ends in extraction

  Scenario: Extract through the visible controls
    Given the housing estate is open in the game
    When the scout confirms the package and exit on the map
    Then the game reports extraction
