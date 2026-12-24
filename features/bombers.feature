Feature: Bomber waves
  Mules come in bursts, with time between them to go on the attack.

  Scenario: Each wave is bigger than the last
    Given a player who stays on the pad
    When 215 seconds pass in the mission
    Then 1 Mule has been launched
    When 25 seconds pass in the mission
    Then 4 Mules have been launched

  Scenario: Nothing launches between waves
    Given a player who stays on the pad
    When 240 seconds pass in the mission
    Then 4 Mules have been launched
    When 70 seconds pass in the mission
    Then 4 Mules have been launched

  Scenario: Wrecking half the bays halves the waves
    Given a player who stays on the pad
    And half the launch bays are destroyed
    When 440 seconds pass in the mission
    Then 8 Mules have been launched
