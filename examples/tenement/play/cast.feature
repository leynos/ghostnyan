Feature: Meet the cast under the same rules as the squad

  Scenario: The case and the biscuit tin
    Given both tenants are detained in No Hot Water
    When Onyx reaches the tenant with the case
    Then only Carmen is still waiting at her original rescue sign
    And the field record plays back with the same resident

  Scenario: A stationary worker is not a new combatant
    Given Ken is visible on the subway platform
    When the player inspects his work area
    Then the crew profile costs no action and offers no shot
    And smoke removes Ken from the current observation
