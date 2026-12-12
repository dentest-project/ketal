Feature: Close my account
  Signed in people close their own account, which removes them from every organization and project.

  Background:
    Given these people are registered:
      | username | password      |
      | Alice    | correct horse |
      | Bob      | correct horse |
    And Bob created the organization "Acme"
    And Alice is a member of the organization "Acme" with the permission read
    And I am signed in as Alice

  Scenario: The account can no longer be used to log in
    When I want to close my account
    And I want to login with:
      | subject  | Alice         |
      | password | correct horse |
    Then it fails because the credentials are invalid

  Scenario: The closed account leaves its organizations
    When I want to close my account
    And Bob wants to list the organization members with:
      | organization | Acme |
    Then the answer lists:
      | user | permissions |
      | Bob  | admin       |

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to close my account
    Then I am denied access

  Scenario: The organizations whose last administrator closes their account are archived
    Given I am signed in as Bob
    When I want to close my account
    And Alice wants to show the organization with:
      | organization slug | acme |
    Then the answer contains:
      | name     | Acme |
      | archived | yes  |

  Scenario: The projects whose last administrator closes their account are archived
    Given Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permission write
    When I want to close my account
    And Bob wants to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | title    | Rocket |
      | archived | yes    |

  Scenario: The projects keeping another administrator are not archived
    Given Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permission admin
    When I want to close my account
    And Bob wants to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | title    | Rocket |
      | archived | no     |

  Scenario: The projects of an organization keeping an administrator are not archived
    Given Alice created the public project "Rocket" in the organization "Acme"
    When I want to close my account
    And Bob wants to show the project with:
      | project slug      | rocket |
      | organization slug | acme   |
    Then the answer contains:
      | title    | Rocket |
      | archived | no     |

  Scenario: The projects of an organization left without administrator are archived with it
    Given Bob created the public project "Rocket" in the organization "Acme"
    And I am signed in as Bob
    When I want to close my account
    And Alice wants to show the project with:
      | project slug      | rocket |
      | organization slug | acme   |
    Then the answer contains:
      | title    | Rocket |
      | archived | yes    |
