Feature: List the projects of an organization
  Anyone sees the public projects of an organization, by title. Its members also see its
  internal projects. Members of a private project see it, and administrators of the
  organization see all of its private projects.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Alice created the public project "Public Roadmap" in the organization "Acme"
    And Alice created the internal project "Handbook" in the organization "Acme"
    And Alice created the private project "Secret Plan" in the organization "Acme"
    And Alice created the private project "Pet Project"
    And Bob is a member of the organization "Acme"
    And Charlie is a member of the organization "Acme" with the permission admin

  Scenario: Members of the organization see its public and internal projects
    Given I am signed in as Bob
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          | visibility |
      | Handbook       | internal   |
      | Public Roadmap | public     |

  Scenario: Members of a private project see it too
    Given Bob is a member of the project "Secret Plan" with the permission read
    And I am signed in as Bob
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          |
      | Handbook       |
      | Public Roadmap |
      | Secret Plan    |

  Scenario: Administrators of the organization see all of its projects
    Given I am signed in as Charlie
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          |
      | Handbook       |
      | Public Roadmap |
      | Secret Plan    |

  Scenario: People outside of the organization only see its public projects
    Given Dave is registered
    And I am signed in as Dave
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          |
      | Public Roadmap |

  Scenario: Someone who is not signed in only sees the public projects
    Given I am not signed in
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          |
      | Public Roadmap |

  Scenario: The projects of an archived organization are listed as archived
    Given the organization "Acme" is archived
    And I am signed in as Bob
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          | archived |
      | Handbook       | yes      |
      | Public Roadmap | yes      |

  Scenario: The projects are listed with their organization and root folder
    Given I am signed in as Bob
    When I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title          | organization | root folder |
      | Handbook       | Acme         | /           |
      | Public Roadmap | Acme         | /           |
