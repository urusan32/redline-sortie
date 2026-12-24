Feature: The edge of the map
  A wall holds the player and enemy planes alike.

  Scenario Outline: The player bounces off the wall
    Given a Kestrel flying straight at the <side> edge
    When the world steps for 1 second at cruise
    Then the jet is inside the wall and flying away from the <side> edge
    And no damage was done

    Examples:
      | side  |
      | north |
      | south |
      | east  |
      | west  |

  Scenario: Enemy planes bounce off the same wall
    Given a Dart flying straight at the north edge
    When the world steps for 1 second at cruise
    Then the Dart has bounced
    And the Dart never left the map

  Scenario: Holding a turn into the wall never gets past it
    Given a Kestrel flying straight at the south edge
    When the player turns hard for 20 seconds
    Then the jet never left the map
