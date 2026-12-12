Feature: List my organizations
  Signed in people see the organizations they are a member of, by name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Initech"
    And Alice created the organization "Acme"
    And Bob created the organization "Globex"
    And I am signed in as Alice

  Scenario: Listing the organizations I belong to
    When I want to list my organizations
    Then the answer lists:
      | name    | slug    |
      | Acme    | acme    |
      | Initech | initech |

  Scenario: Organizations I joined are listed too
    Given Alice is a member of the organization "Globex" with the permission read
    When I want to list my organizations
    Then the answer lists:
      | name    |
      | Acme    |
      | Globex  |
      | Initech |

  Scenario: Someone in no organization
    Given Charlie is registered
    And I am signed in as Charlie
    When I want to list my organizations
    Then the answer lists nothing

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to list my organizations
    Then I am denied access
