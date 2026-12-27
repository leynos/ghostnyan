Feature: Give orders on the tactical map
  Scenario: Extract through the visible controls
    Given the housing estate is open in the game
    When the scout confirms the package and exit on the map
    Then the game reports extraction
