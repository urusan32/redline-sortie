Feature: Anti-air
  Scenario: A SAM site fires one missile at a player in range
    Given a Kestrel circling a SAM site
    When the world steps for 2 seconds at cruise
    Then 1 enemy missile has been fired

  Scenario: An enemy missile can be shot down
    Given a Kestrel in flight with an enemy missile ahead
    When the player holds the trigger for 1 second
    Then the enemy missile is gone
    And no damage was done

  Scenario: An enemy missile hurts
    Given a Kestrel in flight with an enemy missile ahead
    When the world steps for 1.5 seconds at cruise
    Then the jet has 78 hull left

  Scenario: Only so many Darts leave their bays to hunt
    Given a Kestrel in flight far from 12 Darts
    Then 8 Darts are hunting the player
