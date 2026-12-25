Feature: The tether
  Fuel, ammo and repairs pull the jet back to a pad.

  Scenario: Jet goes down when fuel runs out
    Given a Kestrel in flight with 2 seconds of fuel
    When the world steps for 3 seconds at cruise
    Then the jet is destroyed
    And the player respawns at the nearest supply pad after 3 seconds

  Scenario: Slowing down over a pad is enough to land
    Given a Kestrel in flight over a home pad at 100 units per second
    When the world steps for 1.2 seconds at minimum throttle
    Then the jet is landed

  Scenario: Flying fast over a pad does not land
    Given a Kestrel in flight over a home pad at 220 units per second
    When the world steps for 1.2 seconds at cruise
    Then the jet is flying

  Scenario: A full resupply takes about 6 seconds
    Given a Bulwark landed on a home pad with nothing left
    When the world steps for 6.2 seconds at rest
    Then the jet is fully supplied

  Scenario: Ammo loads twice as fast as fuel and repairs
    Given a Kestrel landed on a home pad with nothing left
    When the world steps for 3.2 seconds at rest
    Then the guns, missiles and bombs are full
    And the fuel is about 80 seconds

  Scenario: Leaving early keeps what was loaded
    Given a Kestrel landed on a home pad with nothing left
    When the world steps for 3 seconds at rest
    And the player throttles up
    Then the jet is flying
    And the fuel is about 75 seconds

  Scenario Outline: Fuel burns faster the harder you fly
    Given a Kestrel in flight with 100 seconds of fuel
    When the world steps for 10 seconds at <setting>
    Then the fuel is about <left> seconds

    Examples:
      | setting          | left |
      | minimum throttle | 95   |
      | cruise           | 90   |
      | afterburner      | 70   |

  Scenario: Losing the last pad makes the next loss final
    Given a Kestrel in flight with 2 seconds of fuel
    And every pad is destroyed
    When the world steps for 6 seconds at cruise
    Then the mission is lost
