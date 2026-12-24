Feature: Bombing
  Nearly everything on the ground falls to one bomb, and the ground shows it.

  Scenario Outline: One bomb is enough
    Given a Kestrel in flight
    When a bomb lands on a <site>
    Then that <site> is destroyed

    Examples:
      | site       |
      | launch bay |
      | flak nest  |
      | battery    |
      | gun        |
      | SAM site   |
      | fuel tank  |
      | scrap heap |
      | generator  |

  Scenario: The radar mast is hardened
    Given a Kestrel in flight
    When a bomb lands on a radar mast
    Then that radar mast is standing
    When a bomb lands on a radar mast
    Then that radar mast is destroyed

  Scenario: A bomb craters only the tile it hits
    Given a Kestrel in flight
    When a bomb lands on open ground
    Then exactly 1 tile is wrecked

  Scenario: Bombing the nest on the bridge brings the bridge down
    Given a Kestrel in flight
    When a bomb lands on the bridge
    Then exactly 3 tiles are wrecked
    And the bridge has collapsed there

  Scenario: Water keeps no crater
    Given a Kestrel in flight
    When a bomb lands in the river
    Then exactly 0 tiles are wrecked

  Scenario: Fuel tanks take their neighbours with them
    Given a Kestrel in flight
    When a cannon burst destroys a fuel tank
    And the world steps for 1 second at cruise
    Then the tank beside it is destroyed too
