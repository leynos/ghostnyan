Feature: A squad shares one operation
  Scenario: Extract a package
    Given a squad in the housing estate
    When the scout takes the package and returns
    Then the operation ends in extraction
