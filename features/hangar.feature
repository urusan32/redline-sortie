Feature: Changing jets
  Either jet can be taken from any pad.

  Scenario: Changing jets on a pad
    Given a Kestrel landed on a home pad
    When the player switches jets
    Then the player is in a fully supplied Bulwark
    When the player switches jets
    Then the player is in a fully supplied Kestrel

  Scenario: Changing jets is not a free resupply
    Given a Kestrel landed on a home pad with half of everything
    When the player switches jets
    Then the player is in a Bulwark with about half of everything

  Scenario: Jets cannot be changed in the air
    Given a Kestrel in flight
    When the player switches jets
    Then the player is still in the Kestrel
