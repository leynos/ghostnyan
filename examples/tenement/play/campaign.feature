Feature: Campaign progress
  Scenario: Return after extraction
    Given a new campaign
    When the squad wins No Hot Water and the game reopens
    Then No Hot Water can be replayed and Wash Day is available

  Scenario: A defeat leaves the next operation locked
    Given a new campaign
    When the squad runs out of time in No Hot Water
    Then only No Hot Water is available
