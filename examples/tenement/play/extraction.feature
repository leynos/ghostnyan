Feature: A squad shares one operation
  Scenario: Extract a package
    Given a squad in the housing estate
    When the scout takes the package and returns
    Then the operation ends in extraction

  Scenario: Interrupt a committed attack
    Given a wounded guard facing a reserved carbine
    When the guard commits a shot
    Then only the reaction consumes a roll
    And the cancelled shot is absent from the visible sequence

  Scenario: Release a contested step
    Given a guard and a shield sharing one approach
    When the shield loses its drive before commitment
    Then the guard can withdraw into the released tile

  Scenario: Protect a contested approach during the hostile phase
    Given a guard and a shield sharing one approach
    When the defenders complete the contested phase
    Then the shield keeps the contested tile


  Scenario: Disarm a shield without breaking the radio
    Given the shield can shoot Indigo
    When Indigo disables the rifle
    Then four shots disappear
    And the shield reports to the loader

  Scenario: Enter a flat
    Given Indigo is on the tenement street
    When Indigo walks through the flat door and back
    Then the two openings and five steps cost 28 AP
    And the door closes after each trip

  Scenario: Turn to cover the stair
    Given Onyx has reserved a snapshot
    When she turns anticlockwise across east
    Then she faces north-east with 99 AP and 20 in reserve
    And replay holds the new direction

  Scenario: Hold a flat door open
    Given Indigo is on the tenement street
    When Indigo opens the door, walks inside and closes it
    Then she has 76 AP and the door blocks sight again
    And replay shows the threshold stayed open during the crossing
