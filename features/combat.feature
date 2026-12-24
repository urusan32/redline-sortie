Feature: Combat
  Each weapon has one job.

  Scenario: One bomb destroys a flak nest
    Given a Kestrel in flight
    When a bomb lands on a flak nest
    Then 2 flak nests are left

  Scenario: Clearing the flak line opens the forward pad a minute later
    Given a Kestrel in flight
    When every flak nest is destroyed
    Then the forward pad is closed
    When 61 seconds pass while landed
    Then the forward pad is open

  Scenario: Missiles only lock aircraft
    Given a Kestrel in flight facing a flak nest
    When the player holds the missile button for 1 second
    Then no missile has been fired

  Scenario: A missile downs a Dart
    Given a Kestrel in flight with a Dart ahead
    When the player holds the missile button for 2 seconds
    Then the Dart is destroyed

  Scenario: Cannon rounds do half damage to ground targets
    Given a Kestrel in flight
    When a cannon round hits a flak nest
    Then the flak nest has 48 hull left

  Scenario: Launch bays shrug off cannon rounds
    Given a Kestrel in flight
    When a cannon round hits a launch bay
    Then the launch bay has 49.2 hull left

  Scenario: Darts lose track of the player without the radar mast
    Given a Kestrel in flight with a Dart 700 units away
    Then the Dart is hunting the player
    When the radar mast is destroyed
    Then the Dart is on patrol

  Scenario: Destroying the convoy slows Dart production by half
    Given a Kestrel in flight
    When the convoy is destroyed
    Then each bay builds a Dart every 18 seconds

  Scenario: The mission is won by landing after the last primary falls
    Given a Kestrel in flight
    When every primary target is destroyed
    Then the mission is still being played
    When the player lands on a pad
    Then the mission is won

  Scenario: Missiles reach Darts far beyond the edge of the screen
    Given a Kestrel in flight with a Dart 850 units away
    When the player holds the missile button for 4 seconds
    Then the Dart is destroyed

  Scenario: Planes pass through each other
    Given a Kestrel in flight with a Dart on top of it
    When the world steps for 0.1 seconds at cruise
    Then neither aircraft is damaged

  Scenario: A Dart fires a burst as it closes, then flies on past
    Given a Kestrel in flight with a Dart head on
    When the world steps for 2 seconds at cruise
    Then the Dart has hit the player with gunfire
    And the Dart is behind the player
