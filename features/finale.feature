Feature: The final battles

  Rule: The machine wears three masks

    Scenario: Breaking a mask sheds part of the body
      Given the machine in flight with its masks on
      When the "See" mask breaks
      Then the machine is 5 segments shorter
      And 2 masks are left

    Scenario: A broken mask stays broken when the jet is lost
      Given the machine in flight with its masks on
      And the "Hear" mask at half strength
      When the "See" mask breaks
      And the jet follows through the gate
      And the jet is lost and comes back
      Then 2 masks are left
      And the "Hear" mask is at 95 percent
      And the battle is in the "Shaft"

    Scenario: One strike breaks one mask
      Given the machine in flight with its masks on
      When a strike hits all three masks at their last
      Then 2 masks are left

    Scenario: The machine can only be finished once every mask is off
      Given the machine in flight with its masks on
      When the "See" mask breaks
      And the jet follows through the gate
      And the "Hear" mask breaks
      And the "Speak" mask breaks
      And the jet follows through the gate
      Then the battle phase is "Open"

    Scenario Outline: Only the Speak mask takes the missile lock away
      Given the machine in flight with its masks on
      When it takes away "<sense>" while the jet has a target ahead
      Then the jet <lock> lock on

      Examples:
        | sense | lock   |
        | See   | can    |
        | Hear  | can    |
        | Speak | cannot |

  Rule: Each battle climbs the tower

    Scenario: The first broken mask opens the way up
      Given the machine in flight with its masks on
      When the "Speak" mask breaks
      Then the battle phase is "Gate"
      When the jet follows through the gate
      Then the battle is in the "Shaft"

    Scenario: The last broken mask opens the way to the top
      Given the machine in flight with its masks on
      When the "See" mask breaks
      And the jet follows through the gate
      And the "Hear" mask breaks
      And the "Speak" mask breaks
      And the jet follows through the gate
      Then the battle is in the "Crown"

    Scenario: The bottom of the shaft pushes a jet up without harming it
      Given Terra in her second stage
      When the jet flies down for 10 seconds
      Then the jet is higher than it was
      And the jet is unharmed

    Scenario: Terra cannot be passed in the shaft
      Given Terra in her second stage
      When the jet burns straight up for 6 seconds
      Then she is still ahead of it

    Scenario Outline: Her bloom takes one side of the shaft
      Given Terra in her second stage
      When she blooms at a jet that stays <where>
      Then the jet is <state>

      Examples:
        | where             | state   |
        | on its side       | harmed  |
        | on the other side | unharmed |

    Scenario Outline: Everything thrown down the shaft reaches the jet's height
      Given Terra in her second stage
      When <attack> comes down the shaft
      Then none of it is lost against the walls

      Examples:
        | attack            |
        | a row of petals   |
        | the falling light |

    Scenario: Falling light always leaves a lane open
      Given Terra in her second stage
      When the falling light comes down the shaft
      Then every row has one lane open, next to the last

    Scenario: The wind in the shaft leaves the jet pointing up
      Given Terra in her second stage
      When a wall of wind reaches a jet outside its gap
      And the jet recovers
      Then the jet points up the shaft

    Scenario: Nothing can hurt the jet between two places
      Given the machine in flight with its masks on
      When the "See" mask breaks
      And the jet loiters for 10 seconds
      Then the jet is unharmed

  Rule: Supplies come from the wingman

    Scenario: Flying through a pod
      Given the machine in flight with its masks on
      And the jet has nothing left
      When the jet flies through a pod
      Then it has 5 missiles and 4 bombs

    Scenario: The cannon never runs dry
      Given the machine in flight with its masks on
      When the jet fires for 90 seconds
      Then rounds are still leaving the gun

  Rule: Terra comes when the clamps are cut

    Scenario: The clamps light one at a time
      Given the platform on its clamps
      When 8 seconds pass
      Then 1 clamp is lit

    Scenario: The last clamp brings her
      Given the platform on its clamps
      When all five clamps are cut
      Then the battle phase is "Arrival"

    Scenario: A missile barely marks her
      Given Terra in her first stage
      When a missile hits her
      Then she has lost less than 3 percent of the stage

    Scenario: The wind takes the jet away from its pilot
      Given Terra in her first stage
      When the wind passes over the jet
      Then the jet is out of control

    Scenario Outline: Each wall of wind in the shaft has one way through
      Given Terra in her second stage
      When a wall of wind reaches a jet <where> its gap
      Then the jet <keeps> control

      Examples:
        | where   | keeps |
        | in      | keeps |
        | outside | loses |

    Scenario: She keeps some of her wounds when the jet is lost
      Given Terra in her second stage
      And she has half of the stage left
      When the jet is lost and comes back
      Then she has 85 percent of the stage left

  Rule: Her last act has to be outrun

    Scenario: The blast catches a jet that dawdles, and the run starts again
      Given the run from the blast
      When the jet throttles back until it is lost
      And the jet comes back
      Then the battle phase is "Escape"
      And the jet is at the start of the run
