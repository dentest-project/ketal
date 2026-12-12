Feature: List my projects
  Signed in people see the personal projects they are a member of, by title.
  Projects of organizations are listed with their organization.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Alice created the private project "Zebra"
    And Alice created the public project "Apple"
    And Alice created the private project "Rocket" in the organization "Acme"
    And Bob created the private project "Secret"
    And I am signed in as Alice

  Scenario: Listing my personal projects
    When I want to list my projects
    Then the answer lists:
      | title | slug  | visibility | root folder |
      | Apple | apple | public     | /           |
      | Zebra | zebra | private    | /           |

  Scenario: Projects I joined are listed too
    Given Alice is a member of the project "Secret" with the permission read
    When I want to list my projects
    Then the answer lists:
      | title  |
      | Apple  |
      | Secret |
      | Zebra  |

  Scenario: Someone without projects
    Given Charlie is registered
    And I am signed in as Charlie
    When I want to list my projects
    Then the answer lists nothing

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to list my projects
    Then I am denied access
