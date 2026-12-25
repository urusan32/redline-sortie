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
      And the jet is lost and comes back
      Then 2 masks are left
      And the "Hear" mask is at 90 percent

    Scenario: The machine can only be finished once every mask is off
      Given the machine in flight with its masks on
      When the "See" mask breaks
      And the "Hear" mask breaks
      And the "Speak" mask breaks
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
      Then she has lost less than 2 percent of the stage

    Scenario: The wind takes the jet away from its pilot
      Given Terra in her first stage
      When the wind passes over the jet
      Then the jet is out of control

  Rule: Her last act has to be outrun

    Scenario: The blast catches a jet that dawdles, and the run starts again
      Given the run from the blast
      When the jet throttles back until it is lost
      And the jet comes back
      Then the battle phase is "Escape"
      And the jet is at the start of the run
