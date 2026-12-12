Feature: Leave an organization
  Members leave the organizations they no longer want to be part of.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project write

  Scenario: A member leaves the organization
    Given I am signed in as Bob
    When I want to leave the organization with:
      | organization | Acme |
    And I want to list my organizations
    Then the answer lists nothing

  Scenario: Someone who is not a member
    Given Charlie is registered
    And I am signed in as Charlie
    When I want to leave the organization with:
      | organization | Acme |
    Then it fails because I am not part of the organization

  Scenario: The last administrator cannot leave the organization
    Given I am signed in as Alice
    When I want to leave the organization with:
      | organization | Acme |
    Then it fails because the organization needs an administrator

  Scenario: An administrator leaves once another member administrates the organization
    Given Charlie is registered
    And Charlie is a member of the organization "Acme" with the permission admin
    And I am signed in as Alice
    When I want to leave the organization with:
      | organization | Acme |
    Then it succeeds
